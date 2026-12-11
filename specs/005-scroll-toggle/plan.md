# Implementation Plan: Habilitar/Desabilitar Scroll (Roda de Volume)

**Branch**: `005-scroll-toggle` | **Date**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/005-scroll-toggle/spec.md`

## Summary

Permitir habilitar e desabilitar a roda física de volume (scroll) do HyperX Cloud Flight de forma
experimental e segura, mantendo a escolha entre sessões e sem exigir privilégios elevados. Como o
headset não possui comando HID documentado para desligar a roda pelo próprio firmware
([research.md](./research.md) R1), o sistema opera no **modo alternativo** (`ModoScroll::PeloAplicativo`):
no Linux (X11 e Wayland), captura exclusivamente o nó `/dev/input/event*` do headset via
`ioctl(EVIOCGRAB)` com acesso concedido pela regra `udev` (`TAG+="uaccess"`), bloqueando os giros
antes do sistema operacional sem salto audível e sem afetar outros periféricos; no Windows, declara
explicitamente a indisponibilidade do modo alternativo sem privilégios de administrador (conforme
Princípio I da constituição e FR-007), mantendo o interruptor desabilitado com aviso acionável.

No `hxcf-nucleo`, novos módulos (`scroll.rs` e `bloqueio_scroll/`) expõem os tipos de domínio
(`ModoScroll`, `MotivoIndisponibilidadeScroll`, `DisponibilidadeScroll`, `EstadoScroll`,
`ErroScroll`, `EventoScroll`), o trait mockável `BloqueadorScroll` (com `BloqueadorScrollSimulado`
para testes sem hardware) e a thread `MonitorScroll`. No `hxcf-aplicativo`, `Preferencias`
persiste `scroll_experimental` (padrão `nao`) e `scroll_desabilitado` (preservado mesmo ao
desativar o recurso experimental), a bandeja do sistema já existente mantém o bloqueio ativo quando
a janela é fechada (FR-010) e o cartão **Scroll** segue o `DESIGN.md §6.6`.

## Technical Context

**Language/Version**: Rust `stable` (edição 2024), workspace existente (`hxcf-nucleo` + `hxcf-aplicativo`)

**Primary Dependencies**:
- Existentes: `hidapi`, `thiserror`, `eframe`, `tray-icon`, `notify-rust`, `gtk` (Linux), `winreg` (Windows), `windows` / `windows-core` (Windows), `libpulse-binding` (Linux).
- Nova em `hxcf-nucleo` (justificada em [research.md](./research.md) R2):
  - Linux (`#[cfg(target_os = "linux")]`): **`libc = "0.2"`** (já presente no grafo de dependências; usada exclusivamente para `open`/`close`/`ioctl` de `EVIOCGBIT` e `EVIOCGRAB` em `/dev/input/event*`, sem pacotes `apt` extras no CI).
- Nenhuma dependência nova em `hxcf-aplicativo`.

**Storage**: `preferencias.conf` existente (`crates/hxcf-aplicativo/src/preferencias.rs`), estendido
com as chaves `scroll_experimental` (padrão `nao`) e `scroll_desabilitado` (padrão `nao`,
preservada quando `scroll_experimental` é desativada).

**Testing**: `cargo test --workspace` sem hardware e sem dispositivo `evdev` real, usando
`BloqueadorScrollSimulado`, vetores fixos de parsing sysfs (`id/vendor`, `id/product`) e bitmask
`EV_KEY` (`KEY_VOLUMEUP` / `KEY_VOLUMEDOWN`), testes de `MonitorScroll` (reconexão, falha sem
retry, desativação da flag experimental) e testes de `Preferencias`. Roteiro manual em hardware real
em [quickstart.md](./quickstart.md).

**Target Platform**:
- **Linux desktop (X11 e Wayland)**: modo alternativo suportado sem `root` mediante regra `udev`
  (`empacotamento/linux/70-hxcf.rules` com `TAG+="uaccess"`).
- **Windows 10/11**: modo alternativo **indisponível** sem privilégios de administrador/driver de
  filtro; limitação declarada explicitamente na UI com aviso claro e acionável (Princípio I +
  FR-007).

**Project Type**: aplicativo desktop (bandeja + janela) sobre crate de biblioteca.

**Performance Goals**:
- Com scroll desabilitado, 0% dos giros da roda causam mudança de volume em teste de 1 minuto
  (SC-001).
- Ao reconectar o headset, o estado escolhido é reaplicado em ≤ 5 s (SC-002).
- Desativar a funcionalidade experimental restaura o funcionamento normal da roda imediatamente, sem
  reiniciar o headset (SC-003).

**Constraints**:
- Nenhuma escrita HID ao headset (FR-007, Constituição III).
- Bloquear exclusivamente a roda do HyperX Cloud Flight; teclado e outros periféricos intactos
  (FR-002).
- Em falha ao aplicar/reaplicar, manter/reverter para o último estado confirmado, mostrar erro
  acionável e nunca repetir a escrita automaticamente (FR-012, Constituição III).
- Sem `admin`/`root`; sem rede; sem `unwrap()`/`expect()` em caminhos de I/O.

**Scale/Scope**: 1 headset ativo; 2 módulos novos no núcleo (`scroll`, `bloqueio_scroll/{mod,linux,windows,simulado}`) e ajustes em `hxcf-aplicativo`, `70-hxcf.rules` e `README.md`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Princípio / Regra | Avaliação | Status |
|---|---|---|
| I. Rust multiplataforma | Código em Rust `stable`. O modo alternativo funciona em Linux (X11 e Wayland) e tem sua limitação no Windows declarada explicitamente na spec, no plano e na UI (permitido pelo Princípio I e exigido por FR-007). Código específico de SO isolado atrás do trait `BloqueadorScroll` e `#[cfg(target_os = ...)]` | ✅ |
| II. Núcleo isolado | Tipos de domínio (`ModoScroll`, `DisponibilidadeScroll`, `EstadoScroll`, `ErroScroll`, `EventoScroll`), trait `BloqueadorScroll` e `MonitorScroll` vivem em `hxcf-nucleo`, sem dependência de UI; erros tipados sem `unwrap`/`expect` em I/O | ✅ |
| III. Segurança do dispositivo | Nenhuma escrita HID enviada ao headset (sem comando documentado/verificado); funcionalidade atrás de flag experimental desligada por padrão (FR-004); falhas mantêm o último estado confirmado e não repetem em loop (FR-012) | ✅ |
| IV. Testável sem hardware | `BloqueadorScroll` abstraído por trait com `BloqueadorScrollSimulado` atrás da feature `simulado`; parsing de sysfs e bitmask `EV_KEY` testados com vetores fixos; `cargo test` passa sem headset nem `/dev/input/event*` | ✅ |
| V. Escopo enxuto | Apenas habilitar/desabilitar a roda de volume (escopo previsto). Bandeja do sistema já existe no app e tem uso justificado por FR-010 para manter o modo alternativo sem obrigar janela aberta. Dependência `libc` já existe no grafo de dependências | ✅ |
| VI. Português + RFC 430 | Todos os identificadores novos em português sem acentos (`ModoScroll`, `EstadoScroll`, `BloqueadorScroll`, `MonitorScroll`, `ErroScroll`, `scroll_experimental`, `scroll_desabilitado`) | ✅ |
| VII. Design system | Cartão de Scroll conforme `DESIGN.md §6.6` (oculto até ativar experimental, chip "Experimental" `COR_AVISO`, switch `VERMELHO_700` / `COR_VIDRO_ELEVADO`, legenda do modo, opacidade 40% desabilitado, foco `VERMELHO_A200`, operável por teclado) | ✅ |
| Restrições: constantes centralizadas; sem privilégios; sem telemetria | Reutiliza `ID_FABRICANTE`, `ID_PRODUTO_CLOUD_FLIGHT_ANTIGO` e `ID_PRODUTO_CLOUD_FLIGHT_NOVO` de `constantes.rs`; Linux usa `udev` com `TAG+="uaccess"` (sem `root`); Windows sem `admin`; zero acesso à rede | ✅ |
| Mensagens acionáveis | Indisponibilidade no Windows, ausência de regra `udev` no Linux e falhas de aplicação exibem mensagens claras com ação recomendada ([contracts/ui-scroll.md](./contracts/ui-scroll.md)) | ✅ |

**Re-check pós-design (Fase 1)**: `research.md`, `data-model.md`, `contracts/core-api.md`,
`contracts/ui-scroll.md` e `quickstart.md` preservam todas as linhas acima ✅. Nenhuma violação;
`Complexity Tracking` vazio.

## Project Structure

### Documentation (this feature)

```text
specs/005-scroll-toggle/
├── spec.md              # Especificação clarificada (2026-12-10)
├── plan.md              # Este arquivo
├── research.md          # Fase 0 (HID, evdev/EVIOCGRAB no Linux, limitação Windows, bandeja, preferências)
├── data-model.md        # Fase 1 (entidades, transições, diagrama de estados)
├── quickstart.md        # Fase 1 (validação automatizada + roteiro manual em hardware)
├── contracts/
│   ├── core-api.md      # API pública de scroll em hxcf-nucleo
│   └── ui-scroll.md     # Cartão de Scroll, opção experimental, estados e mensagens acionáveis
└── tasks.md             # Fase 2 (/speckit-tasks — ainda não criado)
```

### Source Code (repository root)

```text
crates/
├── hxcf-nucleo/
│   ├── Cargo.toml                           # MOD: + libc (target linux)
│   ├── src/
│   │   ├── lib.rs                           # MOD: reexporta módulos e tipos públicos de scroll
│   │   ├── scroll.rs                        # NOVO: ModoScroll, DisponibilidadeScroll, EstadoScroll, ErroScroll, EventoScroll, MonitorScroll, ControleMonitorScroll
│   │   └── bloqueio_scroll/
│   │       ├── mod.rs                       # NOVO: trait BloqueadorScroll, BloqueadorScrollSistema por target_os, parsers puros sysfs/EV_KEY
│   │       ├── linux.rs                     # NOVO: evdev (/sys/class/input + open + EVIOCGBIT + EVIOCGRAB)
│   │       ├── windows.rs                   # NOVO: implementação que reporta PlataformaSemSuporte sem admin
│   │       └── simulado.rs                  # NOVO: BloqueadorScrollSimulado + AlavancaScrollSimulado para testes
│   └── tests/
│       ├── hardware.rs                      # MOD: teste #[ignore] somente-leitura de disponibilidade do scroll
│       └── monitor_scroll.rs                # NOVO: testes de integração do MonitorScroll com BloqueadorScrollSimulado
└── hxcf-aplicativo/
    └── src/
        ├── main.rs                          # MOD: inicia MonitorScroll, repassa EventoScroll e conexão, aplica preferências
        ├── bandeja.rs                       # MOD: garantir encerramento limpo liberando o bloqueio ao clicar em "Sair"
        ├── janela.rs                        # MOD: opção experimental nas configurações + cartão Scroll (DESIGN.md §6.6)
        ├── mensagens.rs                     # MOD: textos do cartão, legenda do modo e mensagens acionáveis
        ├── preferencias.rs                  # MOD: + scroll_experimental e scroll_desabilitado
        └── tema.rs                          # MOD: tokens do interruptor (switch) e chip "Experimental"
empacotamento/linux/70-hxcf.rules            # MOD: adicionar regra uaccess para SUBSYSTEM=="input", KERNEL=="event*"
README.md                                    # MOD: documentar scroll experimental, regra udev atualizada e limitação no Windows
```

**Structure Decision**: mantém o workspace de duas crates (`hxcf-nucleo` e `hxcf-aplicativo`) sem
criar crates extras. O bloqueio de scroll fica isolado atrás do trait `BloqueadorScroll` em
`hxcf-nucleo/src/bloqueio_scroll/`, espelhando a arquitetura já adotada em `audio/` (`003-volume-control`),
para cumprir o Princípio II (núcleo isolado sem UI) e o Princípio IV (testável sem hardware). O
`MonitorScroll` roda em thread independente do `Monitor` HID e do `MonitorVolume`.

## Complexity Tracking

Nenhuma violação da constituição; nada a justificar.
