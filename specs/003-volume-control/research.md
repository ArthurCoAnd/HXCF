# Research: Controle de Volume (`003-volume-control`)

**Date**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

Todas as decisões abaixo fecham as lacunas técnicas antes do design de Fase 1. Nenhuma escrita HID
nova é introduzida nesta feature: o volume do HyperX Cloud Flight é controlado pelo mixer de áudio
do sistema operacional (Assumptions da spec).

---

## R1. API de áudio no Windows (Core Audio / WASAPI)

- **Decision**: Usar a crate oficial **`windows`** (com features mínimas: `Win32_System_Com`,
  `Win32_Media_Audio`, `Win32_Media_Audio_Endpoints`, `Win32_Foundation`) para acessar
  `IMMDeviceEnumerator`, `IDeviceTopology` e `IAudioEndpointVolume`.
- **Rationale**:
  - É a API nativa do Windows para controlar o volume de um endpoint específico sem alterá-lo como
    dispositivo padrão (FR-006, Assumptions) e sem privilégios de administrador (Constituição).
  - `GetMasterVolumeLevelScalar` / `SetMasterVolumeLevelScalar` operam na escala perceptual
    `0.0..=1.0`, idêntica à exibida pelo mixer do Windows (atendendo SC-002 com folga, erro ≤ 1 pp).
  - `GetMute` / `SetMute` operam diretamente sobre o estado de mudo nativo do sistema (FR-003,
    FR-004).
  - `IAudioEndpointVolumeCallback` e `IMMNotificationClient` notificam mudanças de volume, mudo e
    adição/remoção/desativação do endpoint em tempo real (< 100 ms, atendendo SC-003 ≤ 1 s) sem
    polling contínuo.
- **Alternatives considered**:
  - `windows-sys`: exige gerenciar ponteiros COM, `AddRef`/`Release` e vtables manualmente,
    aumentando risco de vazamento e código `unsafe`.
  - `cpal`: voltada a streams de reprodução/captura; não expõe controle de volume/mudo de endpoint
    do mixer do SO.

---

## R2. Identificação exclusiva do HyperX Cloud Flight no Windows (FR-006, SC-004)

- **Decision**: Identificar o endpoint de saída (`eRender`, `DEVICE_STATE_ACTIVE`) percorrendo
  `IDeviceTopology` (`IMMDevice::Activate::<IDeviceTopology>` → `GetConnector(0)` →
  `GetConnectedTo` → `IPart::GetTopologyObject` → `GetDeviceId`) e verificando se a string do
  adaptador contém `VID_0951` junto com `PID_16C4` ou `PID_1723` (constantes de
  `hxcf-nucleo/src/constantes.rs`).
- **Rationale**:
  - O nome amigável (`PKEY_Device_FriendlyName`) pode ser renomeado pelo usuário nas configurações
    de som do Windows e pode coincidir parcialmente com outros headsets HyperX (ex.: Cloud Flight S
    ou Cloud II Wireless).
  - O caminho do adaptador obtido via `IDeviceTopology` contém o identificador USB real
    (`vid_0951&pid_16c4` ou `vid_0951&pid_1723`, insensível a maiúsculas/minúsculas), garantindo
    que nenhum outro dispositivo de áudio seja tocado (SC-004).
  - O parser desse identificador é uma função pura testável com vetores fixos sem hardware.
- **Alternatives considered**:
  - Filtrar por `PKEY_Device_FriendlyName` contendo `"HyperX Cloud Flight"`: frágil a renomeação
    e a variantes não suportadas.
  - SetupAPI / `CM_Get_DevNode_Property`: mais verboso e traz dependência extra de APIs PnP quando
    `IDeviceTopology` já está dentro de `Win32_Media_Audio`.

**Inferência a confirmar em hardware (Windows)**: validar no teste manual (`quickstart.md`) o
formato exato de `adapter_topo.GetDeviceId()` para o receptor PID `0x1723` / `0x16C4`. Caso algum
driver exponha o VID/PID apenas via `PKEY_Device_InstanceId` do adaptador, o parser continua o
mesmo.

---

## R3. API de áudio no Linux (PipeWire e PulseAudio)

- **Decision**: Usar **`libpulse-binding` 2.x** (protocolo nativo PulseAudio via
  `ThreadedMainloop` + `Context`), com `libpulse-dev` adicionado às dependências de build no Linux
  (`.github/workflows/ci.yml` e `README.md`).
- **Rationale**:
  - Cobre tanto **PipeWire** (via `pipewire-pulse`, padrão nas distribuições desktop atuais) quanto
    **PulseAudio**, usando uma única API estável e madura, sem privilégios de `root`.
  - Funciona de forma síncrona em thread dedicada (`ThreadedMainloop`), sem introduzir `tokio` nem
    runtime assíncrono no workspace (Constituição V — Escopo Enxuto).
  - Cada sink expõe `device.vendor.id` e `device.product.id` na `proplist`, permitindo filtrar
    exatamente por `0951` + `16c4`/`1723` (mesmas constantes centralizadas de `constantes.rs`),
    atendendo FR-006 e SC-004.
  - `Context::subscribe(InterestMaskSet::SINK)` entrega eventos em tempo real quando a roda física
    do headset, o mixer do sistema ou outro programa altera volume/mudo ou quando o sink é
    adicionado/removido/desabilitado (SC-003 ≤ 1 s).
- **Alternatives considered**:
  - `pulseaudio` (Rust puro, sem `libpulse-dev`): exige `tokio` + `futures`, adicionando uma árvore
    grande de dependências assíncronas ao projeto.
  - `pipewire` (`libpipewire`): não funciona em sistemas ainda com PulseAudio puro e exige
    `libpipewire-0.3-dev` + `clang`/`bindgen`.
  - Chamar `pactl` / `wpctl` como subprocesso: frágil a localização de saída, exige polling para
    detectar a roda física e não tem garantia de latência/tipagem.

---

## R4. Escala de volume e arredondamento (SC-002)

- **Decision**:
  - **Windows**: `nivel_pct = (scalar.clamp(0.0, 1.0) * 100.0).round() as u8`;
    `scalar = f32::from(nivel_pct) / 100.0`.
  - **Linux (PulseAudio/PipeWire)**: usar `Volume::NORMAL.0` (`65536`) como referência de 100%.
    Leitura: usa `sink.volume.avg()` (média dos canais), convertendo
    `((avg.0 as f64 / 65536.0) * 100.0).round().clamp(0.0, 100.0) as u8`. Escrita:
    `((nivel_pct as f64 / 100.0) * 65536.0).round() as u32`, aplicada uniformemente a todos os
    canais do sink (preservando `sink.volume.len()`).
- **Rationale**:
  - Ambas as fórmulas correspondem exatamente ao que o mixer nativo do Windows e o `pavucontrol` /
    GNOME / KDE exibem para 0–100%.
  - O erro de arredondamento máximo em ida e volta é ≤ 1 ponto percentual, abaixo do limite de 2 pp
    da SC-002.
  - Se o volume no Linux estiver acima de 100% (amplificação > `PA_VOLUME_NORM`), a leitura é
    limitada a 100% para respeitar a faixa `0–100%` da FR-001.
- **Alternatives considered**:
  - Escala linear em dB (`GetMasterVolumeLevel` no Windows): não coincide com a porcentagem do
    mixer do sistema e produz saltos perceptuais ruins.

---

## R5. Sincronia com a roda física do headset (US3, FR-004, SC-003)

- **Decision**: Não interceptar nem enviar relatórios HID para volume; receber mudanças da roda
  física através das notificações do próprio subsistema de áudio do SO (`IAudioEndpointVolumeCallback`
  no Windows; `InterestMaskSet::SINK` no Linux).
- **Rationale**:
  - Como documentado nas Assumptions da spec, a roda física do Cloud Flight envia eventos HID de
    Consumer Control (`Volume Increment` / `Volume Decrement`) tratados pelo SO, que altera o
    volume do endpoint de áudio e dispara a notificação nativa em milissegundos.
  - O mesmo mecanismo cobre alterações feitas por outros programas (mixer do sistema, atalhos de
    teclado), unificando FR-004 e US3 sem código duplicado e sem risco de dessincronia.
  - Quando a feature 005 desabilitar a roda física, o controle via API de áudio do SO continua
    funcionando normalmente (Edge Case da spec).
- **Alternatives considered**:
  - Polling periódico (ex.: a cada 500 ms): desperdiça CPU e piora a latência perto do limite de
    1 s da SC-003. Mantemos apenas um timeout de segurança no laço para checar comandos e parada.

---

## R6. Arraste em tempo real sem fila (FR-002, Edge Case)

- **Decision**: Implementar um `ControladorArraste` puro no `hxcf-nucleo` com intervalo mínimo de
  **50 ms** entre envios durante o arraste.
  - Enquanto o usuário arrasta, valores intermediários substituem o valor pendente (nunca entram em
    fila).
  - Quando `agora - ultimo_envio >= 50 ms`, o valor atual é liberado para envio imediato.
  - Ao soltar o controle, se o valor final diferir do último valor enviado, ele é enviado
    imediatamente.
  - Se o headset desconectar durante o arraste, o pendente é descartado sem envio.
- **Rationale**:
  - 50 ms (~20 atualizações/s) dá resposta audível imediata durante o arraste (US1, SC-001) sem
    sobrecarregar COM/PulseAudio com eventos por frame.
  - Como é lógica pura parametrizada por `Instant`, é 100% testável sem `sleep`.
- **Alternatives considered**:
  - Debounce puro (esperar o usuário parar por N ms antes de enviar): impede ouvir o volume mudar
    enquanto arrasta continuamente.
  - Enviar a cada frame da UI: gera fila de escritas atrasadas em movimentos rápidos.

---

## R7. Arquitetura de threads e separação entre `hxcf-nucleo` e `hxcf-aplicativo`

- **Decision**:
  - `hxcf-nucleo` expõe os tipos de domínio (`NivelVolume`, `EstadoVolume`, `ErroAudio`,
    `EventoAudio`), o controlador puro de arraste (`ControladorArraste`), o trait `ControleAudio`
    (com `ControleAudioSimulado` atrás da feature `simulado`), a implementação de plataforma
    (`ControleAudioSistema`, atrás de `#[cfg(target_os = ...)]`) e o `MonitorVolume` (thread
    dedicada seguindo o mesmo padrão de `Monitor`).
  - `hxcf-aplicativo` conecta os eventos de conexão do `Monitor` ao `MonitorVolume` (informando
    quando `EstadoConexao` entra ou sai de `Conectado`), encaminha ações explícitas da UI
    (`definir_nivel`, `alternar_silenciado`) e renderiza o cartão de volume conforme `DESIGN.md §6.4`.
- **Rationale**:
  - Atende integralmente ao Princípio II da Constituição (núcleo isolado sem UI, expondo tipos de
    domínio `Volume`/`EstadoVolume` e erros tipados) e ao Princípio IV (100% testável sem hardware
    e sem servidor de áudio via `ControleAudioSimulado`).
  - Manter `MonitorVolume` separado do `Monitor` HID evita acoplar I/O de áudio do SO ao laço de
    relatórios HID (se o serviço de áudio travar ou estiver indisponível, bateria e conexão
    continuam intactas — FR-008).
- **Alternatives considered**:
  - Colocar o acesso a áudio diretamente em `hxcf-aplicativo`: violaria o Princípio II da
    Constituição, que cita explicitamente `Volume` como tipo de domínio exposto pelo núcleo.
  - Embutir o áudio dentro do `Monitor` HID: acoplaria dois subsistemas independentes e poderia
    atrasar eventos de bateria/conexão se o subsistema de áudio demorar.
