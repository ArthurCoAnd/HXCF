# Pesquisa (Fase 0): Detecção e Conexão do Headset

**Feature**: `001-device-connection` | **Data**: 2026-12-09

Fontes citadas (referenciadas pelo código como `S1`–`S4` no módulo de constantes):

- **S1**: https://github.com/srn/hyperx-cloud-flight-wireless — `index.js`, `README.md` (Node)
- **S2**: https://github.com/kondinskis/hyperx-cloud-flight — `src/cloud_flight.rs`, `Cargo.toml`,
  `README.md`, `99-hyperx-cloud-flight.rules` (Rust, hidapi)
- **S3**: https://github.com/Sapd/HeadsetControl — `lib/devices/hyperx_cloud_flight.hpp` (C++)
- **S4**: https://github.com/ruabmbua/hidapi-rs (`Cargo.toml` v2.6.7) e
  https://docs.rs/hidapi/latest/hidapi/struct.HidApi.html

Legenda de status: **Confirmado** = presente em ao menos uma fonte citada;
**Inferência** = dedução nossa, MUST ser verificada em hardware antes de virar comportamento
definitivo (teste `#[ignore]` + registro no PR).

---

## R1. Forma da interface do usuário

- **Decision**: aplicativo residente com **ícone na bandeja + janela pequena** (`tray-icon` +
  `eframe`/`egui`), consumindo `hxcf-nucleo` pela API pública. Decisão tomada pelo usuário em
  2026-12-09.
- **Rationale**: as features 002 (aviso único de bateria baixa a 15%) e 005 (reaplicar a escolha
  de scroll ao reconectar) exigem um processo que continue rodando. A bandeja dá isso sem manter
  uma janela aberta; a janela mostra estado e, nas próximas features, os controles.
- **Alternatives considered**:
  - *Núcleo + CLI agora (`hxcf status --watch`)*: rápido de validar, mas obrigaria a revisitar
    002/005 com um daemon. Rejeitado.
  - *GUI só com janela*: avisos e reaplicação só funcionariam com a janela aberta. Rejeitado.
  - *Duas interfaces (CLI + GUI)*: viola YAGNI (Princípio V).

## R2. Identificação do dispositivo (VID/PID)

- **Decision**: suportar exatamente:

  | Modelo | VID | PID | Status | Fonte |
  |---|---|---|---|---|
  | Cloud Flight ("old") | `0x0951` | `0x16C4` | Confirmado | S1, S2, S3 |
  | Cloud Flight ("new") | `0x0951` | `0x1723` | Confirmado | S2, S3 |

  Qualquer outro VID/PID (inclusive outros HyperX e variantes HP `0x03F0`) é ignorado (FR-006).
- **Rationale**: só esses dois têm fonte. Nenhuma fonte documenta variantes HP nem Cloud Flight
  S/2; incluí-las violaria o Princípio III e a restrição de constantes com origem.
- **Alternatives considered**: aceitar qualquer VID `0x0951` com nome "Cloud Flight" — rejeitado
  (pegaria modelos com protocolo diferente).

## R3. Interfaces HID (coleções / usage pages)

- **Decision**:
  - Coleção de **status/bateria**: usage page `0xFF53`, usage `0x0303` — **Confirmado (S1)**.
    É nela que a consulta de status é escrita e a resposta lida.
  - **Achado em hardware (Windows 11, PID `0x1723`, 2026-12-09)**: o receptor novo **não tem**
    `0xFF53`. Coleções enumeradas (interface `MI_03`, sem número de série): `0x000C/0x0001`,
    `0xFFC0/0x0001`, `0xFF90/0x0303`, `0xFF00/0x0001`. A consulta `21 FF 05` escrita uma vez em
    `0xFF90/0x0303` recebeu nela a resposta de 20 bytes (`21 FF 05 10 EB …`). Nenhuma fonte
    (S1–S3) cita `0xFF90`; S2 e S3 abrem por VID/PID sem escolher coleção. O núcleo aceita
    `0xFF53` ou `0xFF90` com usage `0x0303` como coleção de status. O PID `0x16C4` com `0xFF53`
    continua só confirmado pela S1.
  - Eventos de **ligar/desligar e mudo**: usage page `0xFFC0`, relatórios de 2 bytes —
    **Confirmado (S1, comentários do código)**. Mudo do microfone: `65 04` = mutado,
    `65 00` = desmutado (informado pelo usuário, 2026-12-09); fora do escopo desta feature, o
    núcleo ignora.
  - Eventos de **volume**: usage page `0x000C` (Consumer), relatórios de 5 bytes — **Confirmado
    (S1)**; usado apenas pela feature 003.
  - O monitor abre a coleção `0xFF53` (status) e a `0xFFC0` (eventos de energia). Se as duas
    entradas tiverem o **mesmo caminho** (comum no Linux/hidraw: um nó com várias coleções),
    abre-se **um único canal** e os relatórios são roteados pelo conteúdo via
    `protocolo::interpretar` — abrir o mesmo caminho duas vezes faria cada handle receber todos
    os relatórios e um leitor "roubaria" os do outro. **Inferência**, verificar em hardware.
- **Rationale**: no Windows cada top-level collection é um caminho hidapi distinto (por isso S1
  força libusb no Windows; nós não). Abrir por usage page funciona nos dois cenários.
- **Alternatives considered**: `open(vid, pid)` sem filtro (S2/S3) — funciona no Linux, mas no
  Windows pode abrir a coleção errada.

## R4. Agrupamento de entradas por receptor físico

- **Decision**: um receptor físico = **uma entrada de status (usage page `0xFF53` ou `0xFF90`, usage `0x0303`; ver acima)**. As demais entradas
  (mesmo VID/PID) são associadas a ele pelo número de série, se não vazio; sem série, assume-se
  um único receptor por grupo de coleções enumeradas em sequência. "Mais de um receptor" =
  mais de uma entrada de status. **Inferência**, verificar com dois receptores. Qual receptor é
  usado está em R14.
- **Rationale**: o hidapi devolve uma entrada por interface/coleção; contar entradas cruas faria
  o caso de borda "dois receptores" disparar sempre.
- **Alternatives considered**: agrupar pelo prefixo do caminho USB — formato de caminho difere
  entre backends; frágil.

## R5. Determinar se o headset está ligado (sem alterar estado)

- **Decision**:
  1. Ao encontrar o receptor (início ou hotplug), enviar **uma** consulta de status:
     relatório de 20 bytes `21 FF 05` + 17×`00` na coleção `0xFF53` — **Confirmado (S1, S2,
     S3)**. Resposta de 15 ou 20 bytes — **Confirmado (S1, S3)**.
  2. Resposta recebida em até **1 s** → `Conectado`. Sem resposta → `HeadsetDesligado`.
  3. Depois disso, o estado segue os eventos espontâneos: `64 01` = ligado, `64 03` = desligado
     — **Confirmado (S1, S2)** para ligar/desligar pelo botão. Ao receber `64 01`, reenviar uma
     única consulta (como S1/S2) para confirmar.
     Que o receptor também envie `64 03` quando o headset **sai de alcance** é **Inferência**.
     Se o teste em hardware mostrar que não envia, ativa-se a consulta de status periódica a
     cada **4 s** enquanto `Conectado`, permitida pela exceção de FR-008 (clarificação de
     2026-12-09): uma por ciclo, sem retry; sem resposta → `HeadsetDesligado`. Pior caso
     4 s + 1 s de timeout = 5 s, dentro de SC-002. Fica em `ConfigMonitor::intervalo_consulta_periodica`
     (`None` por padrão; o valor final é decidido pela tarefa de verificação em hardware).
     **Verificação em hardware (T030, Windows 11, PID `0x1723`, 2026-12-09)**, 2 min ouvindo
     todas as coleções, sem escrita do teste (o app aberto consultava a cada ~5 s):
     - Botão desligar → `64 03` na `FFC0` (duas vezes, em 9,6 s e 33,0 s), junto de um relatório
       `01 00 00 00 00` na `000C`. Botão ligar → `64 01` e logo `65 00` (microfone desmutado) na
       `FFC0`. **Confirmado em hardware** também para o PID `0x1723`.
     - Com o headset desligado, a consulta periódica do app **não recebeu resposta** (nenhum
       relatório na `FF90` entre 9,6 s e 16,7 s): sem resposta → `HeadsetDesligado` funciona.
     - **Perda de alcance não reproduzida**: as respostas a cada ~5 s não pararam em nenhum
       momento, então o sinal nunca caiu. Se o receptor envia `64 03` ao sair de alcance
       continua **Inferência**.
     - Decisão: `ConfigMonitor::default()` do núcleo segue `None`; o aplicativo já liga a
       consulta periódica (intervalo da bateria, feature 002), que cobre a perda de alcance
       pelo caminho "sem resposta" verificado acima.
  4. Sem repetição em loop: no máximo uma consulta por transição de evento/hotplug. Se a escrita
     falhar, o estado fica `HeadsetDesligado`, um `Aviso` com o erro é emitido para a UI e o
     monitor aguarda o próximo evento ou hotplug, sem reenviar.
- **Rationale**: SC-001 (2 s) e US1 cenário 2 exigem distinguir "receptor sem headset" já na
  abertura; esperar passivamente um evento `64 xx` pode nunca acontecer. A consulta é uma
  leitura de status com formato documentado em três fontes independentes; não altera nenhuma
  configuração (FR-008, Princípio III).
- **Alternatives considered**:
  - *Somente passivo*: mostraria "estado do headset desconhecido" até o usuário ligar/desligar
    o headset — viola SC-001. Fica como fallback se a consulta for rejeitada pelo SO.
  - *Consulta periódica (S1 faz a cada 5 min)*: desnecessária para conexão; a feature 002
    decidirá o intervalo de bateria.
- **Nota de interpretação da resposta** (para a feature 002, não usada aqui): S1/S2 tratam
  `buf[3]` como flag (0x0E/0x0F/0x10) e `buf[4]` como valor; S3 lê `buf[3..5]` como milivolts
  big-endian. São compatíveis (0x0E/0x0F/0x10 são o byte alto da tensão). Esta feature usa
  apenas "houve resposta válida de 15/20 bytes".

## R6. Hotplug (conectar/remover receptor)

- **Decision**: **polling** de enumeração a cada **1 s** (`HidApi::refresh_devices()`), na
  thread do monitor. A primeira enumeração acontece **imediatamente** em `Monitor::iniciar`,
  sem esperar o primeiro tick.
- **Rationale**: o crate `hidapi` 2.6.x não tem API de hotplug — **Confirmado (S4)**. Enumerar
  HID é barato (ms). Pior caso de detecção: 1 s (polling) + 1 s (timeout da consulta) = 2 s,
  dentro de SC-001 (2 s) e SC-002 (5 s). Desligar o headset é detectado pelo evento `64 03`
  (imediato).
- **Alternatives considered**: `udev` monitor (Linux) + `RegisterDeviceNotification`
  (Windows) — dois caminhos de plataforma para ganho irrelevante; viola Princípio V.

## R7. Backend hidapi por plataforma

- **Decision**: `hidapi = { version = "2.6", default-features = false, features =
  ["linux-static-hidraw", "windows-native"] }` — nomes de features **Confirmados (S4)**.
- **Rationale**: hidraw mantém o driver do kernel (áudio e teclas de mídia continuam
  funcionando); libusb desanexaria o driver. Hidraw também lista o dispositivo via sysfs mesmo
  sem permissão de abertura, o que viabiliza R8. `windows-native` não exige drivers extras nem
  admin.
- **Alternatives considered**: `linux-native` (puro Rust, via udev crate) — viável, mas sem
  vantagem clara; manter o backend C mais usado. libusb — rejeitado (acima).

## R8. Distinguir "Sem permissão" de "Não encontrado" (Linux)

- **Decision**: enumeração encontra a entrada → tentar abrir `DeviceInfo::path()` (ex.
  `/dev/hidraw3`) com `std::fs::OpenOptions` leitura+escrita; `io::ErrorKind::PermissionDenied`
  → `SemPermissao`. Só então abrir via hidapi.
- **Rationale**: erro tipado do SO, sem parsear a string de erro do hidapi; garante SC-003
  (100%). Implementado atrás de `#[cfg(target_os = "linux")]` dentro do transporte.
- **Alternatives considered**: parsear `HidError` — texto instável entre versões.

## R9. Regra udev

- **Decision**: arquivo `empacotamento/linux/70-hxcf.rules`:

  ```text
  KERNEL=="hidraw*", ATTRS{idVendor}=="0951", ATTRS{idProduct}=="16c4", TAG+="uaccess"
  KERNEL=="hidraw*", ATTRS{idVendor}=="0951", ATTRS{idProduct}=="1723", TAG+="uaccess"
  ```

  Instalação: copiar para `/etc/udev/rules.d/`, `udevadm control --reload-rules`,
  `udevadm trigger`, reconectar o receptor.
- **Rationale**: base Confirmada em S2 (`MODE="0666"`); trocamos por `TAG+="uaccess"`, que dá
  acesso só ao usuário da sessão ativa (mais restrito que 0666). Prefixo `70-` porque `uaccess`
  precisa ser aplicado antes de `73-seat-late.rules`.
- **Alternatives considered**: `MODE="0666"` (S2) — mundialmente gravável; grupo `plugdev` (S1)
  — não existe em todas as distros.

## R10. Dispositivo ocupado

- **Decision**: mapear para `Ocupado` somente erros específicos de abertura: Windows
  `ERROR_SHARING_VIOLATION` (32). `ERROR_ACCESS_DENIED` (5) fica como `Hid` (mensagem genérica
  com ação) até M9 mostrar qual código o software oficial provoca; se for 5, mapear para
  `Ocupado` e atualizar esta seção. Isso vale na abertura com o dispositivo
  presente; Linux `EBUSY`. Demais erros → `ErroDispositivo::Hid` (mensagem genérica com ação).
- **Como obter o código no Windows**: do `HidError` do backend `windows-native`, ou de
  `GetLastError` logo após a falha; validar em T033.
- **Rationale**: hidapi abre com compartilhamento no Windows e hidraw permite múltiplas
  aberturas, então "ocupado" é raro; não devemos rotular erros desconhecidos como ocupado.
  **Inferência** — verificar com o software oficial aberto no Windows.

## R11. Bandeja + janela (Windows e Linux)

- **Decision**: `tray-icon` + `eframe` (egui). A **janela abre ao iniciar** o app (SC-001 mede
  o que o usuário vê); fechar a janela a esconde na bandeja; clicar no ícone a reabre. Ícone
  muda conforme o estado; tooltip com o texto do estado. Sem bandeja disponível (ex.: GNOME sem
  extensão AppIndicator) a janela sozinha basta e fechar encerra o app. No Linux, `tray-icon`
  exige um loop GTK próprio (`gtk::init` + loop em thread dedicada, comunicando com o `eframe`
  por canal) e as bibliotecas `libgtk-3-dev`, `libxdo-dev` e `libayatana-appindicator3-dev`.
- **Rationale**: as duas crates cobrem Windows e Linux com a mesma API, são mantidas (Tauri /
  egui) e não exigem runtime web.
- **Alternatives considered**: `ksni` (só Linux) + `tray-icon` (Windows) — duas
  implementações; Tauri — pesado para uma tela de status; `iced` — sem bandeja nativa.
- **Risco**: integração GTK/eframe no Linux é a parte mais frágil; validar cedo (tarefa de
  spike) em GNOME (com extensão AppIndicator) e KDE.

## R12. Concorrência

- **Decision**: `std::thread` + `std::sync::mpsc` no núcleo (sem tokio). O monitor roda em uma
  thread, emite `EventoConexao` por canal; a UI consome e chama `ctx.request_repaint()`.
- **Rationale**: Princípio V; I/O HID é bloqueante e pouco frequente.
- **Alternatives considered**: tokio/async-hid — dependência grande sem ganho.

## R13. Comandos de LED e scroll

- Nenhuma fonte (S1–S3) documenta comandos de LED ou desabilitar a roda. Registrado aqui
  para as features 004/005; fora do escopo desta feature.

## R14. Escolha do receptor com mais de um conectado

- **Decision**: o monitor guarda `receptor_ativo: Option<DispositivoId>`.
  1. Enquanto o receptor ativo continuar enumerado, ele é mantido, mesmo que outros apareçam.
  2. Sem receptor ativo (início, ou o ativo foi removido), cada candidato é aberto e recebe
     **uma** consulta de status (a mesma de R5; uma por conexão de receptor, como FR-008
     permite). O primeiro, em ordem de enumeração, cujo headset responde vira o ativo. Se nenhum
     responder, vira o primeiro em ordem de enumeração.
  3. Os candidatos não escolhidos são fechados e não recebem mais nenhuma escrita até o ativo
     sumir. `receptores_extras` = candidatos − 1.
- **Rationale**: atende a clarificação de 2026-12-09 ("manter o atual; ao iniciar, preferir o
  que tem headset respondendo") e dá resultado determinístico para o teste M8, ao contrário de
  "o primeiro encontrado", que depende da ordem de enumeração.
- **Alternatives considered**: deixar o usuário escolher na janela — mais UI e identidade
  persistente por receptor, fora do escopo; "qualquer um" — resultado instável entre reinícios.

## R15. Iniciar com o sistema (FR-009)

- **Decision**: módulo `inicio_automatico` em `hxcf-aplicativo` (é uma preocupação do app e do
  SO, não do dispositivo; Princípio II), com uma implementação por plataforma atrás de
  `#[cfg(target_os)]`:
  - **Windows**: valor `HXCF` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` com
    `"<caminho do exe>" --bandeja`. HKCU não exige admin. Crate `winreg` (API segura e mantida
    para o registro; chamar `windows-sys` diretamente exigiria `unsafe`).
  - **Linux**: arquivo `$XDG_CONFIG_HOME/autostart/hxcf.desktop` (padrão
    `~/.config/autostart/`), com `Exec="<caminho do exe>" --bandeja`, escrito com `std::fs`.
    Especificação XDG Autostart, suportada por GNOME e KDE.
  - A **própria entrada do SO é a fonte de verdade**: a janela lê se ela existe para mostrar a
    opção e a cria/remove ao alternar. Não há arquivo de configuração próprio.
  - O argumento `--bandeja` faz o app iniciar só na bandeja (sem abrir a janela) quando a
    bandeja existe; sem bandeja, a janela abre normalmente. Aberto pelo usuário, sem argumento,
    a janela sempre abre (SC-001).
  - Erro ao criar/remover a entrada → mensagem acionável e a opção volta ao estado real lido
    do SO.
- **Rationale**: FR-009 pede opção desligada por padrão, sem admin, persistente. Usar o
  mecanismo nativo evita duplicar estado (opção marcada mas entrada ausente). O mesmo binário
  serve para as duas plataformas.
- **Alternatives considered**: crate `auto-launch` — cobre também macOS e outras formas
  (YAGNI) e esconde o caminho/argumentos usados; arquivo de configuração próprio + entrada do SO
  — dois lugares para manter sincronizados; Agendador de Tarefas do Windows — mais complexo e
  pode pedir elevação.
- **Testabilidade**: as funções recebem o diretório base (Linux) ou o nome do valor (Windows)
  como parâmetro; os testes usam um diretório temporário e um nome de valor exclusivo de teste,
  removido ao final.
