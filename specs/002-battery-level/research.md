# Pesquisa (Fase 0): Nível de Bateria

**Feature**: `002-battery-level` | **Data**: 2026-12-09

Fontes: as mesmas da 001 ([research da 001](../001-device-connection/research.md)), com a
numeração S1–S4. Para esta feature, foram lidas de novo:

- **S1**: srn/hyperx-cloud-flight-wireless, `index.js` (licença MIT).
- **S3**: Sapd/HeadsetControl, `lib/devices/hyperx_cloud_flight.hpp` (licença GPL-3.0).
- **S5**: documentação do `notify-rust` em <https://docs.rs/notify-rust/latest/notify_rust/>
  (versão 4.19.0 na consulta).

Legenda: **Confirmado** = presente em ao menos uma fonte citada. **Inferência** = dedução
nossa, que MUST ser verificada em hardware (teste `#[ignore]` ou passo manual do quickstart,
com o resultado registrado no PR).

---

## R1. Modelo de interpretação da resposta de status

- **Decision**: ler os bytes 3–4 da resposta (15 ou 20 bytes) como tensão em milivolts,
  big-endian: `mv = (b[3] << 8) | b[4]`. **Confirmado (S3)**.
- **Rationale**:
  - A S1 trata o byte 3 como flag (`0x0E`/`0x0F`/`0x10`) e o byte 4 como valor. É o mesmo
    dado visto de outro jeito: as flags são o byte alto da tensão (`0x0E00` = 3584 mV,
    `0x1000` = 4096 mV).
  - A curva da S3 dá resolução de 1%; a tabela da S1 tem degraus de 5 a 10 pontos e nunca
    mostra menos de 10%, o que esconderia o alerta crítico de ≤ 5% do DESIGN.md §6.3.
  - As duas fontes concordam bem: em 3840 mV, a S3 dá 68% e a S1 dá 70%.
- **Licença**: a S3 é GPL-3.0. Reimplementamos só a fórmula (coeficientes de um ajuste
  numérico), com atribuição no `constantes.rs`, sem copiar código. Este repositório ainda não
  tem licença, então a decisão final fica com o mantenedor.
- **Alternatives considered**:
  - *Tabela da S1 (MIT)*: fallback documentado, caso a curva da S3 não possa ser usada. Custa
    resolução e o piso de 10%.
  - *Curva própria medida em hardware*: exigiria descargas completas instrumentadas; fora do
    escopo agora.

## R2. Conversão de milivolts para porcentagem

- **Decision** (S3, **Confirmado**), avaliada nesta ordem:
  1. `mv > 4107` (`0x100B`) → carregando, **sem porcentagem**.
  2. `mv > 3975` → 100%.
  3. `mv > 3648` → polinômio
     `p(v) = 2.547505e-8·v⁴ − 3.900299e-4·v³ + 2.238321·v² − 5706.256·v + 5452299.0`.
  4. `mv ≤ 3648` → `0.00125·v` (linear).

  O resultado é arredondado com `f64::round` (metade para longe de zero, como o `roundf` da
  S3) e limitado a 0–100. **O cálculo MUST usar `f64`**: os termos chegam a ~3×10⁷ e se
  cancelam até ~100; em `f32`, esse cancelamento erraria vários pontos.
- **Vetores de teste** da função de conversão mV → % isolada, calculados com `f64`. No monitor,
  a classificação da R3 roda antes: com `b[3] = 0x10` (≥ 4096 mV), a conversão não é usada, e
  4096–4107 mV vira 100% `Descarregando` (flag desligada) ou `Completo` (flag ligada).

  | mV | Ramo | % |
  |---|---|---|
  | 3584 | linear | 4 |
  | 3648 | linear | 5 |
  | 3649 | polinômio | 5 |
  | 3700 | polinômio | 16 |
  | 3800 | polinômio | 55 |
  | 3900 | polinômio | 82 |
  | 3950 | polinômio | 93 |
  | 3975 | polinômio | 100 |
  | 3976 | cheio | 100 |
  | 4107 | cheio | 100 |
  | 4108 | carregando | — |

- **Rationale**: a curva é contínua entre os ramos (3648 → 4,56; 3649 → 4,65) e crescente na
  faixa útil, o que combina com o filtro "só desce" da FR-008.
- **Alternatives considered**: interpolação linear entre 3,6 V e 4,0 V. Mais simples, mas sem
  fonte e muito imprecisa no meio da curva de uma bateria de lítio.

## R3. Carregando e "Carga completa"

- **Decision**:

  | Bytes | Interpretação | Fonte |
  |---|---|---|
  | `b[3] = 0x10` e `b[4] ≥ 12` (mV > 4107) | `Carregando`, sem porcentagem | S3 (S1 só a partir de `b[4] ≥ 20`) |
  | `b[3] = 0x10` e `b[4] ≤ 11` (4096–4107 mV) | "100%, sem carregar" nas duas fontes → **candidato a carga completa** | S1 (`≤ 11 → 100`), S3 (`> 3975 → 100`) |
  | `b[3] ∈ {0x0E, 0x0F}` | `Descarregando` com porcentagem (R2) | S1, S3 |

  O caso "candidato a carga completa" segue a clarificação da spec:
  - com `carga_completa_experimental = true` → `EstadoCarga::Completo`, nível 100%;
  - com a flag desligada (padrão) → `EstadoCarga::Descarregando`, nível 100%, sem rótulo
    (o que as duas fontes dizem).
- **Disagreement**: para `b[4]` entre 12 e 19 (4108–4115 mV), a S1 não emite bateria nem
  "carregando". Seguimos a S3 (`Carregando`) por ser a regra mais simples e contínua.
- **Risco (Inferência)**: com o cabo ainda ligado e a bateria quase cheia, a tensão pode cair
  para 4096–4107 mV. Nesse caso, o app mostra 100% sem "Carregando", embora o cabo esteja
  ligado. Logo depois de tirar o cabo, o esperado é o contrário: a tensão fica acima de
  4107 mV por algum tempo e "Carregando" continua aparecendo. O passo M4 do quickstart mede os
  dois casos e registra os bytes.

## R4. Faixa válida e leituras descartadas

- **Decision**: a resposta só é aceita com `b[3] ∈ {0x0E, 0x0F, 0x10}` (3584–4351 mV). Fora
  disso → `LeituraStatus::ForaDaFaixa`: a leitura é descartada, o valor exibido não muda e o
  estado de conexão continua `Conectado` (a resposta existiu). **Confirmado (S1)**: a S1 não
  emite bateria para outros valores de byte 3.
- **Inferência**: perto de descarregar, a tensão pode cair abaixo de 3584 mV (`0x0D..`). Nesse
  caso o app mantém o último valor (~4%) até o headset desligar. Verificar na descarga
  completa do quickstart; se acontecer, ampliar a faixa com a evidência registrada.
- **Vetores de teste**: `b[3] = 0x00`, `0x0D`, `0x11`, `0xFF` → descartada; respostas de 14 e
  21 bytes continuam rejeitadas pelo `interpretar` da 001.
- **Achado em hardware (2026-12-09, Windows, PID `0x1723`)**: o receptor expõe as coleções
  `000C/0001`, `FFC0/0001`, `FF90/0303` e `FF00/0001`, e **nenhuma** `FF53/0303` (que vem só
  da S1, restrita ao `0x16C4`). S3 e `kondinskis/hyperx-cloud-flight` não filtram por coleção.
  A sonda (teste `sonda_colecao_ff90_do_receptor_novo`) enviou a consulta uma vez a
  `FF90/0303` e recebeu nela `21 FF 05 10 F4 …` (20 bytes, 4340 mV = carregando). A 001 passou
  a aceitar `FF53` ou `FF90` com usage `0x0303` (research R4 da 001).

## R5. Frequência da consulta (FR-002)

- **Decision**: o app inicia o monitor com `intervalo_consulta_periodica = Some(5 s)`.
  `ConfigMonitor::default()` continua `None`, então os testes e o padrão documentado da 001
  não mudam. Um único timer atende às duas features. Se a verificação de hardware da 001
  exigir 4 s, usa-se 4 s, que também atende a SC-003, e a FR-002 passa a dizer "no máximo a
  cada 5 s".
- **Rationale**: as fontes só informam bateria em resposta à consulta (S1 consulta a cada
  5 min, S3 só sob demanda). Pior caso para "Carregando": 5 s + 1 s de espera = 6 s ≤ 10 s
  (SC-003).
- **Alternatives considered**: um segundo timer só para bateria. Duplicaria as escritas sem
  ganho.

## R6. Onde cada resposta de status é tratada

- **Decision**: `Relatorio::RespostaStatus` passa a carregar a `LeituraStatus`, e um único
  método do monitor (`registrar_leitura`) aplica a leitura, venha ela de onde vier:
  1. da primeira consulta, na escolha do receptor (`escolher`);
  2. da reconsulta depois do evento `64 01`;
  3. da consulta periódica;
  4. de uma resposta que chegue pelo `ler_eventos`, no canal de status.
- **Filtro FR-008** (`FiltroExibicao`, no núcleo):
  - é reiniciado ao entrar em `Conectado` e quando a carga termina (`Carregando`/`Completo` →
    `Descarregando`); a primeira leitura depois disso é exibida direto;
  - em `Descarregando`, o valor exibido só desce, e só quando 2 leituras seguidas ficam abaixo
    dele (passa a mostrar a mais recente). Leitura igual ou maior zera a contagem;
  - leituras `ForaDaFaixa` não contam nem zeram a contagem.
- **Resposta perdida**: com a consulta a cada 5 s, uma única resposta perdida leva ao caminho
  da 001 (sem resposta → `HeadsetDesligado`). O cartão mostra "—" por um ciclo e o filtro
  reinicia, e a primeira leitura depois disso pode ser maior, porque a tensão se recupera em
  repouso. A clarificação aceita isso: FR-008 e SC-002(a) valem dentro de uma mesma conexão. O
  passo M6 do quickstart conta quantas vezes acontece.
- **FR-006 estrutural**: o `Retrato` monta `bateria` só no ramo `Conectado`; nos outros
  estados o campo é `None` por construção. Ao sair de `Conectado`, o filtro é descartado.

## R7. Notificação nativa (aviso de bateria baixa)

- **Decision**: crate `notify-rust` 4.x, só no `hxcf-aplicativo`, encapsulada em
  `notificacao.rs` (uma função `mostrar(titulo, corpo) -> Result<(), ErroNotificacao>`).
- **Rationale** (S5): cobre Linux (especificação XDG de notificações via D-Bus) e Windows
  (`winrt-notification`); `show()` devolve `Result`. Implementar isso à mão exigiria D-Bus no
  Linux e WinRT/COM no Windows, dois caminhos de plataforma com `unsafe`. O `tray-icon` não
  oferece balão de notificação.
- **A verificar na implementação (tarefa de spike)**:
  - a S5 não documenta o AppUserModelID no Windows; a notificação pode aparecer atribuída a
    outro programa (por exemplo, PowerShell). Aceitável para esta feature; registrar o que
    aparece;
  - quais features do crate evitam dependências desnecessárias no Linux (zbus x dbus) e o
    impacto no tamanho do binário;
  - Linux sem servidor de notificações: `show()` falha.
- **Resultado do spike T002 (2026-12-09)**:
  - Configuração: `notify-rust` 4.19 com `default-features = false, features = ["z"]` (D-Bus
    via `zbus`, em Rust puro: nenhum pacote apt novo no CI). A feature `images` fica de fora.
  - Windows 11: `show()` devolveu `Ok`. Pelo código do crate (`windows.rs`), sem `app_id` a
    notificação usa `Toast::POWERSHELL_APP_ID`, então aparece atribuída ao **Windows
    PowerShell**. Um AppUserModelID próprio só funciona com o app instalado (atalho no menu
    Iniciar), o que fica fora desta feature.
  - **Pendente**: KDE e GNOME (com e sem servidor de notificações) não foram testados; fazer
    junto com o roteiro manual (T036, M10).
- **Falha**: uma notificação que falha não é repetida. O app mostra uma vez o aviso interno
  "Não foi possível mostrar a notificação de bateria baixa…" no cartão de bateria e registra o
  erro no log.
- **Alternatives considered**: toast interno da janela (o DESIGN.md §6.8 exige notificação
  nativa e a janela pode estar escondida); `winrt-toast` + `zbus` direto (duas dependências e
  dois caminhos).

## R8. Preferências locais

- **Decision**: arquivo `preferencias.conf`, uma `chave=valor` por linha (`sim`/`nao`), lido
  ao iniciar e regravado inteiro ao mudar uma opção:
  - `aviso_bateria_baixa` (padrão `sim`), alternado pela caixa "Avisar quando a bateria
    estiver baixa";
  - `carga_completa_experimental` (padrão `nao`). Sem controle na UI nesta feature; é editado
    à mão e documentado no README. A tela de configurações experimentais vem com a 005
    (DESIGN.md §6.6).

  Caminho: `%APPDATA%\HXCF\preferencias.conf` no Windows; no Linux,
  `$XDG_CONFIG_HOME/hxcf/preferencias.conf`, com padrão `~/.config/hxcf/`. Arquivo ausente,
  linha inválida ou valor desconhecido → valor padrão daquela chave, sem erro. Falha ao gravar
  → mensagem acionável, e a caixa volta ao valor efetivamente em uso.
- **Rationale**: duas chaves booleanas não justificam `serde` + `toml` (Princípio V). O
  diretório segue o mesmo padrão do início automático (research R15 da 001).
- **Alternatives considered**: registro do Windows (dois mecanismos por plataforma); `toml`
  (dependência para duas linhas).

## R9. Lógica do aviso de bateria baixa (FR-004)

- **Decision**: máquina de estados pura `AvisoBateria` em `hxcf-aplicativo`, alimentada pela
  thread `repassar` a cada `Retrato` (funciona com a janela escondida), usando o valor **já
  filtrado** (o mesmo que a UI exibe).
  - Começa **armado**.
  - Armado + `Descarregando` + nível ≤ 15% → notifica (se a preferência estiver ligada) e
    desarma.
  - `Carregando` ou `Completo` → rearma.
  - Valor exibido ≥ 20% (`LIMITE_REARME`, 5 pontos acima do limite) → rearma. Isso cobre a
    carga feita com o headset desligado: na reconexão, a primeira leitura vem alta. A margem
    evita rearmar quando a tensão apenas se recupera em repouso (15% → 17%).
  - Desconectar (`bateria = None`) não muda o estado: "uma vez por descarga" vale mesmo se o
    headset for desligado e religado sem carregar. Reiniciar o app zera o estado, e o aviso pode aparecer de
    novo ("ao abrir o app", clarificação).
  - Preferência desligada: a máquina continua andando, mas não notifica. Religar a preferência
    não dispara aviso retroativo.
- **Rationale**: a oscilação 15 ↔ 16 não rearma, o que garante SC-004 ("exatamente uma vez").
  Usar o valor filtrado impede que uma leitura ruidosa isolada dispare um aviso que a tela não
  mostra.

## R10. Apresentação na janela

- **Decision**: cartão "Bateria" entre "Conexão" e "Início automático", conforme o DESIGN.md
  §6.3 e a ordem de cartões do DESIGN.md (Conexão → Bateria → …):
  - anel de progresso circular;
  - porcentagem em `TEXTO_DESTAQUE` com algarismos tabulares;
  - "Carregando" ou "Carga completa" abaixo;
  - ≤ 15% em `COR_AVISO`, ≤ 5% em `VERMELHO_A400`;
  - sem leitura, "—" no centro.

  O desenho do anel usa o `Painter` do egui (arcos), sem crate nova. A bateria na bandeja
  (tooltip/ícone) fica fora desta feature (adiada na clarificação).
