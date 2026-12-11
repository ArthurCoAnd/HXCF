---

description: "Lista de tarefas da feature 005-scroll-toggle"
---

# Tasks: Habilitar/Desabilitar Scroll (Roda de Volume)

**Input**: documentos de design em `specs/005-scroll-toggle/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md),
[data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: incluídos. A constituição (Princípio IV) exige testes sem hardware para parsers
sysfs/bitmask `EV_KEY`, regras de domínio e transporte simulado (`BloqueadorScrollSimulado`),
garantindo que `cargo test --workspace` passe sem headset conectado.

**Organization**: tarefas agrupadas por user story (P1 → P2). Dependência de plataforma, tipos de
domínio e backends Linux/Windows/simulado ficam nas Phases 1 e 2.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependência pendente)
- **[Story]**: user story da spec (`US1`, `US2`)
- Caminhos relativos à raiz do repositório; estrutura em [plan.md](./plan.md#source-code-repository-root)
- Citações de campos usam a forma `data-model.md › Entidade.campo`
- Antes de implementar, carregar a skill `ponytail`; commits pela skill `git-commit` (AGENTS.md)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: declarar dependência Linux no núcleo e atualizar a regra `udev` para acesso sem `root` ao dispositivo de entrada do headset

- [X] T001 Adicionar `libc = "0.2"` em `[target.'cfg(target_os = "linux")'.dependencies]` de `crates/hxcf-nucleo/Cargo.toml` e ampliar `empacotamento/linux/70-hxcf.rules` com as regras `SUBSYSTEM=="input", KERNEL=="event*", ATTRS{idVendor}=="0951", ATTRS{idProduct}=="16c4"|"1723", TAG+="uaccess"` (research R2)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: tipos de domínio de scroll, trait `BloqueadorScroll`, parsers puros sysfs/`EV_KEY`, transporte simulado e backends Linux/Windows

**⚠️ CRITICAL**: nenhuma user story começa antes desta fase

- [X] T002 Criar `crates/hxcf-nucleo/src/scroll.rs` com `ModoScroll` (`data-model.md › ModoScroll.PeloHeadset`, `data-model.md › ModoScroll.PeloAplicativo`), `MotivoIndisponibilidadeScroll` (`data-model.md › MotivoIndisponibilidadeScroll.PlataformaSemSuporte`, `data-model.md › MotivoIndisponibilidadeScroll.SemPermissao`, `data-model.md › MotivoIndisponibilidadeScroll.DispositivoNaoEncontrado`), `DisponibilidadeScroll` (`data-model.md › DisponibilidadeScroll.Disponivel`, `data-model.md › DisponibilidadeScroll.Indisponivel`), `EstadoScroll` (`data-model.md › EstadoScroll.desabilitado`, `data-model.md › EstadoScroll.modo`), `ErroScroll` (`data-model.md › ErroScroll.PlataformaSemSuporte`, `data-model.md › ErroScroll.SemPermissao`, `data-model.md › ErroScroll.DispositivoNaoEncontrado`, `data-model.md › ErroScroll.FalhaIo`) e `EventoScroll` (`data-model.md › EventoScroll.Atualizado`, `data-model.md › EventoScroll.Indisponivel`, `data-model.md › EventoScroll.Desabilitado`, `data-model.md › EventoScroll.Erro`) conforme `contracts/core-api.md`
- [X] T003 Criar `crates/hxcf-nucleo/src/bloqueio_scroll/mod.rs` com o trait `BloqueadorScroll` (`contracts/core-api.md`) e funções puras de correspondência VID/PID no sysfs (`0x0951` + `0x16C4`/`0x1723` via `crates/hxcf-nucleo/src/constantes.rs`) e verificação de bitmask `EV_KEY` para `KEY_VOLUMEUP` (115) e `KEY_VOLUMEDOWN` (114), com testes unitários usando vetores fixos rejeitando outros dispositivos (FR-002) (depende de T002)
- [X] T004 [P] Criar `crates/hxcf-nucleo/src/bloqueio_scroll/simulado.rs` com `BloqueadorScrollSimulado`, `AlavancaScrollSimulado` e `bloqueador_scroll_simulado()` sob `#[cfg(any(test, feature = "simulado"))]` conforme `contracts/core-api.md` (depende de T002, T003)
- [X] T005 [P] Implementar o backend Linux em `crates/hxcf-nucleo/src/bloqueio_scroll/linux.rs` descobrindo `/sys/class/input/event*/device/id/{vendor,product}`, validando `EVIOCGBIT(EV_KEY)` com o parser de T003, aplicando `ioctl(EVIOCGRAB, 1/0)` via `libc`, mapeando `EACCES`/`EPERM` para `ErroScroll::SemPermissao` e liberando o descritor em `Drop`, sem `unwrap`/`expect` em I/O (research R2) (depende de T001, T002, T003)
- [X] T006 [P] Implementar o backend Windows em `crates/hxcf-nucleo/src/bloqueio_scroll/windows.rs` retornando `DisponibilidadeScroll::Indisponivel(MotivoIndisponibilidadeScroll::PlataformaSemSuporte)` e `Err(ErroScroll::PlataformaSemSuporte)` (research R3, FR-007) (depende de T002, T003)
- [X] T007 Expor `BloqueadorScrollSistema` via `#[cfg(target_os = ...)]` em `crates/hxcf-nucleo/src/bloqueio_scroll/mod.rs` e reexportar a API pública de scroll em `crates/hxcf-nucleo/src/lib.rs` conforme `contracts/core-api.md`; confirmar `cargo test --workspace` (depende de T004, T005, T006)

**Checkpoint**: núcleo compila em Windows e Linux; tipos de scroll, parsers sysfs/`EV_KEY` e `BloqueadorScrollSimulado` testados

---

## Phase 3: User Story 1 - Desabilitar a roda de volume (Priority: P1) 🎯 MVP

**Goal**: permitir habilitar a opção experimental nas configurações, exibir o cartão **Scroll** (`DESIGN.md §6.6`) e desabilitar/habilitar exclusivamente a roda de volume do HyperX Cloud Flight quando conectado e suportado, com aviso claro no Windows ou sem permissão, e sem retry em loop em caso de falha.

**Independent Test**: `cargo test --workspace` cobre `MonitorScroll` (FR-001, FR-006, FR-011, FR-012), `Preferencias` e mensagens acionáveis; roteiro manual `quickstart.md` Cenários A e D.

### Tests for User Story 1

- [X] T008 [US1] Escrever testes de integração em `crates/hxcf-nucleo/tests/monitor_scroll.rs` com `BloqueadorScrollSimulado`: ativar/desativar scroll manualmente emite `EventoScroll::Atualizado`; fora de `"Conectado"` emite `EventoScroll::Desabilitado` e ignora alterações (FR-011); plataforma indisponível/sem permissão emite `EventoScroll::Indisponivel`; falha em `definir_desabilitado` emite `EventoScroll::Erro` e mantém último estado confirmado sem retry em loop (FR-012) (depende de T007)

### Implementation for User Story 1

- [X] T009 [US1] Implementar `MonitorScroll` e `ControleMonitorScroll` (`iniciar`, `controle`, `eventos`, `atualizar_conexao`, `definir_experimental`, `definir_desabilitado`, `encerrar`) em `crates/hxcf-nucleo/src/scroll.rs` conforme `contracts/core-api.md` (depende de T007, T008)
- [X] T010 [P] [US1] Adicionar `scroll_experimental` (`data-model.md › Preferencias.scroll_experimental`) e `scroll_desabilitado` (`data-model.md › Preferencias.scroll_desabilitado`) em `crates/hxcf-aplicativo/src/preferencias.rs` com padrão `false` e testes unitários de leitura/gravação e linhas inválidas
- [X] T011 [P] [US1] Adicionar tokens do interruptor (switch) e chip `"Experimental"` em `crates/hxcf-aplicativo/src/tema.rs` conforme `DESIGN.md §6.6`
- [X] T012 [P] [US1] Adicionar rótulos de estado, legenda do modo (`PeloAplicativo`/`PeloHeadset`) e mensagens acionáveis (`PlataformaSemSuporte`, `SemPermissao`, `DispositivoNaoEncontrado`, `ErroScroll`) em `crates/hxcf-aplicativo/src/mensagens.rs` conforme `contracts/ui-scroll.md`, com testes unitários no mesmo arquivo
- [X] T013 [US1] Integrar `MonitorScroll` em `crates/hxcf-aplicativo/src/main.rs`: iniciar `MonitorScroll::iniciar(BloqueadorScrollSistema::novo(), ...)`, manter estado/disponibilidade/erro de scroll em `Estado`, repassar `EventoScroll` em thread dedicada e encaminhar `atualizar_conexao` a partir do `Monitor` HID (depende de T009, T010, T012)
- [X] T014 [US1] Adicionar a opção experimental nas configurações e desenhar o cartão **Scroll** abaixo de **Volume** em `crates/hxcf-aplicativo/src/janela.rs` conforme `DESIGN.md §6.6` e `contracts/ui-scroll.md`: oculto quando `scroll_experimental == false`, chip `"Experimental"` (`COR_AVISO`), interruptor customizado com rótulo `"Desabilitar roda de volume"` operável por teclado com foco `VERMELHO_A200`, persistência de `scroll_desabilitado` em `preferencias.conf` ao alternar (com tratamento de `FALHA_SALVAR_PREFERENCIA`), opacidade 40% fora de `"Conectado"` ou indisponível, legenda do modo e mensagens acionáveis (depende de T011, T012, T013)

**Checkpoint**: US1 completa e funcional (MVP); `cargo test --workspace` passa e o usuário consegue ativar o recurso experimental e controlar o bloqueio da roda

---

## Phase 4: User Story 2 - Manter a escolha entre sessões (Priority: P2)

**Goal**: manter a escolha do usuário após reiniciar o aplicativo/computador ou desligar e religar o headset, preservar a preferência ao desativar temporariamente a opção experimental e manter o bloqueio ativo enquanto o app estiver minimizado na bandeja do sistema (liberando ao sair).

**Independent Test**: `cargo test --workspace` cobre reconexão, preservação de preferência e encerramento limpo em `monitor_scroll.rs`; roteiro manual `quickstart.md` Cenários B e C.

### Tests for User Story 2

- [X] T015 [P] [US2] Acrescentar testes de integração em `crates/hxcf-nucleo/tests/monitor_scroll.rs` cobrindo US2 e FR-003/FR-005/FR-012: reconexão reaplica `scroll_desabilitado` uma única vez (sem loop em erro); desconexão libera o grab; `definir_experimental(false)` libera a roda imediatamente mantendo a preferência; `definir_experimental(true)` restaura a preferência salva; `encerrar()` libera o grab antes de encerrar a thread (depende de T009)

### Implementation for User Story 2

- [X] T016 [US2] Garantir em `crates/hxcf-aplicativo/src/janela.rs`, `crates/hxcf-aplicativo/src/main.rs` e `crates/hxcf-aplicativo/src/bandeja.rs` que: (a) desativar `scroll_experimental` chama `definir_experimental(false)` sem zerar `scroll_desabilitado` em `preferencias.conf` (FR-005, SC-003); (b) reativar `scroll_experimental` restaura `scroll_desabilitado` automaticamente; (c) clicar em `"Sair"` na bandeja chama `controle_scroll.encerrar()` antes de finalizar o processo (FR-008, FR-010) (depende de T014, T015)

**Checkpoint**: US1 e US2 completas; ciclo de vida entre sessões, bandeja e flag experimental validados

---

## Phase 5: Polish & Cross-Cutting Concerns

**Purpose**: documentação e verificação final automatizada e manual em Windows e Linux

- [X] T017 [P] Atualizar `README.md` documentando o controle experimental da roda de volume, a regra `udev` `70-hxcf.rules` atualizada no Linux e a limitação declarada no Windows sem privilégios de administrador
- [X] T018 [P] Adicionar teste `#[ignore]` somente-leitura em `crates/hxcf-nucleo/tests/hardware.rs` chamando `BloqueadorScrollSistema::novo().disponibilidade()` (sem aplicar grab nem alterar o sistema), imprimindo a disponibilidade detectada
- [ ] T019 Executar a validação completa de `specs/005-scroll-toggle/quickstart.md` (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`) e registrar pendências de teste manual em hardware Linux/Windows _(validação automatizada em Windows concluída; pendente compilação em Linux e teste manual em hardware real)_

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: sem dependências — começa imediatamente (`T001`).
- **Foundational (Phase 2)**: depende de `T001` — bloqueia todas as user stories (`T002`–`T007`).
- **User Story 1 (Phase 3 — P1)**: depende de `T007` — entrega o MVP (`T008`–`T014`).
- **User Story 2 (Phase 4 — P2)**: depende de `T009` e `T014` (`T015`–`T016`).
- **Polish (Phase 5)**: depende das user stories concluídas (`T017`–`T019`).

### Parallel Opportunities

- **Phase 2**: `T002` → `T003` → `T004`, `T005` e `T006` em paralelo (arquivos distintos: `simulado.rs`, `linux.rs`, `windows.rs`).
- **Phase 3 (US1)**: `T010` (`preferencias.rs`), `T011` (`tema.rs`) e `T012` (`mensagens.rs`) em paralelo com `T008`/`T009`.
- **Phase 4 (US2)**: `T015` pode ser escrito em paralelo antes de `T016`.
- **Phase 5**: `T017` (`README.md`) e `T018` (`tests/hardware.rs`) em paralelo antes da validação final `T019`.

---

## Parallel Example: Foundational & User Story 1

```text
# Phase 2 — backends e simulado em paralelo após T002 e T003:
T004 [P] crates/hxcf-nucleo/src/bloqueio_scroll/simulado.rs
T005 [P] crates/hxcf-nucleo/src/bloqueio_scroll/linux.rs
T006 [P] crates/hxcf-nucleo/src/bloqueio_scroll/windows.rs

# Phase 3 (US1) — preferências, tokens e mensagens em paralelo com o MonitorScroll:
T010 [P] [US1] crates/hxcf-aplicativo/src/preferencias.rs
T011 [P] [US1] crates/hxcf-aplicativo/src/tema.rs
T012 [P] [US1] crates/hxcf-aplicativo/src/mensagens.rs
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Concluir Phase 1 (`T001`) + Phase 2 (`T002`–`T007`).
2. Concluir Phase 3 — US1 (`T008`–`T014`).
3. **PARAR e VALIDAR**: rodar `cargo test --workspace` e testar ativação experimental, bloqueio/desbloqueio em Linux e aviso acionável no Windows.

### Incremental Delivery

1. Setup + Foundational → base de bloqueio por plataforma e simulado pronta.
2. US1 (P1) → cartão **Scroll** experimental funcional (MVP entregável).
3. US2 (P2) → persistência entre sessões, reconexão, preservação da escolha e ciclo de vida na bandeja.
4. Polish → `README.md` e validação completa de `quickstart.md`.
