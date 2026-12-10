# Implementation Plan: Controle de Volume

**Branch**: `003-volume-control` | **Date**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/003-volume-control/spec.md`

## Summary

Exibir e controlar o volume de saída (0–100%) e o estado silenciado do HyperX Cloud Flight em
Windows e Linux, mantendo sincronia em tempo real com a roda física do headset e com o mixer do
sistema operacional. Como o Cloud Flight não possui volume interno configurável via HID, o
controle atua exclusivamente sobre o endpoint de áudio do headset no SO — identificado pelo
VID/PID USB (`0x0951` + `0x16C4`/`0x1723`) via Core Audio (`windows`, `IDeviceTopology` +
`IAudioEndpointVolume`) no Windows e via protocolo PulseAudio (`libpulse-binding`, cobrindo
PipeWire e PulseAudio) no Linux.

No `hxcf-nucleo`, novos módulos (`volume.rs` e `audio/`) expõem os tipos de domínio
(`NivelVolume`, `EstadoVolume`, `ErroAudio`, `EventoAudio`), o `ControladorArraste` puro (throttle
de 50 ms sem fila, garantindo aplicação do valor final ao soltar), o trait mockável
`ControleAudio` (com `ControleAudioSimulado` para testes sem hardware) e a thread `MonitorVolume`.
No `hxcf-aplicativo`, o cartão **Volume** segue o `DESIGN.md §6.4`, fica habilitado apenas
quando a feature 001 reporta `"Conectado"` e a saída de áudio está disponível no SO, usa o mudo
nativo do sistema (reativando automaticamente ao mover o slider para > 0%) e exibe mensagens
acionáveis sem repetir escritas em caso de erro.

## Technical Context

**Language/Version**: Rust `stable` (edição 2024), workspace existente (`hxcf-nucleo` + `hxcf-aplicativo`)

**Primary Dependencies**:
- Existentes: `hidapi`, `thiserror`, `eframe`, `tray-icon`, `notify-rust`, `gtk` (Linux), `winreg` (Windows).
- Novas em `hxcf-nucleo` (justificadas em [research.md](./research.md) R1–R3):
  - Windows (`#[cfg(target_os = "windows")]`): **`windows` 0.58+** (apenas features de Core Audio / COM: `Win32_System_Com`, `Win32_Media_Audio`, `Win32_Media_Audio_Endpoints`, `Win32_Foundation`).
  - Linux (`#[cfg(target_os = "linux")]`): **`libpulse-binding` 2.x** (protocolo PulseAudio / `pipewire-pulse`, síncrono via `ThreadedMainloop`, sem `tokio`).
- Nenhuma dependência nova em `hxcf-aplicativo`.

**Storage**: N/A (nível e estado de mudo vivem no mixer nativo do sistema operacional; nenhuma
persistência própria necessária).

**Testing**: `cargo test --workspace` sem hardware e sem servidor de áudio, usando
`ControleAudioSimulado` e vetores fixos (conversão de escala, identificação VID/PID, regra de
mudo/slider, `ControladorArraste`, `MonitorVolume`); roteiro manual em hardware real em
[quickstart.md](./quickstart.md).

**Target Platform**: Windows 10/11 e Linux desktop (x86_64, PipeWire ou PulseAudio), usuário sem
privilégios.

**Project Type**: aplicativo desktop (bandeja + janela) sobre crate de biblioteca.

**Performance Goals**:
- Mudança feita no aplicativo ouvida no headset em ≤ 1 s (SC-001; envio imediato/throttle 50 ms).
- Precisão de exibição ≤ 2 pp em relação ao volume real (SC-002; erro de arredondamento ≤ 1 pp).
- Mudanças pela roda física ou outro programa refletidas na UI em ≤ 1 s em ≥ 95% dos testes
  (SC-003; callbacks nativos de evento sem polling pesado).

**Constraints**:
- Nenhuma escrita HID nova; nunca alterar o volume ao abrir ou conectar (FR-007).
- Nunca alterar outro dispositivo de áudio além do HyperX Cloud Flight (FR-006, SC-004).
- Em falha de escrita, manter/reverter para o último estado conhecido, mostrar erro acionável e
  nunca repetir em loop (FR-008, Constituição III).
- Sem admin/root; sem rede; sem `unwrap()`/`expect()` em I/O.

**Scale/Scope**: 1 headset ativo; 2 módulos novos no núcleo (`volume`, `audio/{mod,windows,linux,simulado}`) e ajustes no app (`main.rs`, `janela.rs`, `mensagens.rs`, `tema.rs`).

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Princípio / Regra | Avaliação | Status |
|---|---|---|
| I. Rust multiplataforma | Mesmo comportamento visível em Windows e Linux. Código de plataforma isolado atrás do trait `ControleAudio` e `#[cfg(target_os = ...)]` em `hxcf-nucleo/src/audio/{windows,linux}.rs` | ✅ |
| II. Núcleo isolado | Tipos de domínio (`NivelVolume`, `EstadoVolume`, `ErroAudio`, `EventoAudio`), `ControladorArraste` e `MonitorVolume` vivem em `hxcf-nucleo`, sem dependência de UI; erros tipados, sem `unwrap`/`expect` em I/O | ✅ |
| III. Segurança do dispositivo | Nenhuma escrita HID nova; abertura/conexão é somente leitura (FR-007); toda escrita de volume/mudo vem de ação explícita do usuário; falhas revertem ao último estado conhecido sem repetir em loop (FR-008) | ✅ |
| IV. Testável sem hardware | `ControleAudio` abstraído por trait com `ControleAudioSimulado` atrás da feature `simulado`; parsers de VID/PID, conversões de escala, regras de mudo e `ControladorArraste` testados com vetores fixos; `cargo test` passa sem headset nem servidor de áudio | ✅ |
| V. Escopo enxuto | Apenas volume de saída e mudo (sem microfone, sem alterar dispositivo padrão). Duas dependências de plataforma justificadas em `research.md` (`windows` no Windows; `libpulse-binding` no Linux, sem `tokio`) | ✅ |
| VI. Português + RFC 430 | Todos os identificadores novos em português sem acentos (`NivelVolume`, `EstadoVolume`, `ControleAudio`, `ControladorArraste`, `MonitorVolume`, `ErroAudio`) | ✅ |
| VII. Design system | Cartão de volume conforme `DESIGN.md §6.4` (slider 6px, alça 20px, algarismos tabulares, botão de silenciar 40×40px, atalhos ±1% e ±10%, foco `VERMELHO_A200`, opacidade 40% desabilitado), usando tokens de `tema.rs` | ✅ |
| Restrições: constantes centralizadas; sem privilégios; sem telemetria | Identificação do endpoint reutiliza `ID_FABRICANTE`, `ID_PRODUTO_CLOUD_FLIGHT_ANTIGO` e `ID_PRODUTO_CLOUD_FLIGHT_NOVO` de `constantes.rs`; sem admin/root; sem acesso à rede | ✅ |
| Mensagens acionáveis | Saída indisponível, falha de leitura e falha de escrita têm textos com ação clara ([contracts/ui-volume.md](./contracts/ui-volume.md)) | ✅ |

**Re-check pós-design (Fase 1)**: `research.md`, `data-model.md`, `contracts/core-api.md`,
`contracts/ui-volume.md` e `quickstart.md` preservam todas as linhas acima ✅. Nenhuma violação;
`Complexity Tracking` vazio.

## Project Structure

### Documentation (this feature)

```text
specs/003-volume-control/
├── spec.md              # Especificação clarificada (2026-12-10)
├── plan.md              # Este arquivo
├── research.md          # Fase 0 (Windows Core Audio, Linux PulseAudio/PipeWire, escala, throttle)
├── data-model.md        # Fase 1 (entidades, transições, diagrama de estados)
├── quickstart.md        # Fase 1 (validação automatizada + roteiro manual em hardware)
├── contracts/
│   ├── core-api.md      # API pública de volume em hxcf-nucleo
│   └── ui-volume.md     # Cartão de volume, estados, teclado e mensagens acionáveis
└── tasks.md             # Fase 2 (/speckit-tasks — ainda não criado)
```

### Source Code (repository root)

```text
crates/
├── hxcf-nucleo/
│   ├── Cargo.toml                   # MOD: + windows (target windows), + libpulse-binding (target linux)
│   ├── src/
│   │   ├── lib.rs                   # MOD: reexporta módulos e tipos públicos de volume e áudio
│   │   ├── volume.rs                # NOVO: NivelVolume, EstadoVolume, ErroAudio, EventoAudio, ControladorArraste, MonitorVolume
│   │   └── audio/
│   │       ├── mod.rs               # NOVO: trait ControleAudio, seleção de ControleAudioSistema por target_os, parsers puros VID/PID e escala
│   │       ├── windows.rs           # NOVO: Core Audio (IMMDeviceEnumerator, IDeviceTopology, IAudioEndpointVolume, callbacks)
│   │       ├── linux.rs             # NOVO: libpulse-binding (ThreadedMainloop, introspect sinks, subscribe SINK)
│   │       └── simulado.rs          # NOVO: ControleAudioSimulado + AlavancaAudioSimulado para testes
│   └── tests/
│       └── monitor_volume.rs        # NOVO: testes de integração do MonitorVolume com ControleAudioSimulado
└── hxcf-aplicativo/
    └── src/
        ├── main.rs                  # MOD: inicia MonitorVolume (com degradação segura se o áudio do SO falhar), repassa EventoAudio e atualiza conexão a partir do Monitor
        ├── janela.rs                # MOD: cartão de Volume (DESIGN.md §6.4), slider customizado, teclado ±1%/±10%, ControladorArraste
        ├── mensagens.rs             # MOD: textos e mensagens acionáveis de volume/mudo/erro
        └── tema.rs                  # MOD: tokens de slider (altura trilha, diâmetro alça, opacidade desabilitado)
.github/workflows/ci.yml             # MOD: adicionar libpulse-dev no apt-get do Linux
README.md                            # MOD: documentar controle de volume e dependência libpulse-dev no Linux
```

**Structure Decision**: mantém o workspace de duas crates (`hxcf-nucleo` e `hxcf-aplicativo`) sem
criar crates extras. O controle de áudio do SO fica atrás de trait em `hxcf-nucleo/src/audio/`
para cumprir o Princípio II (núcleo expõe `NivelVolume`/`EstadoVolume`) e o Princípio IV
(testável sem hardware nem servidor de áudio). O `MonitorVolume` roda em thread independente do
`Monitor` HID para garantir que indisponibilidade ou lentidão do áudio nunca bloqueiem conexão
nem bateria (FR-008).

## Complexity Tracking

Nenhuma violação da constituição; nada a justificar.
