---

description: "Lista de tarefas da feature 003-volume-control"
---

# Tasks: Controle de Volume

**Input**: documentos de design em `specs/003-volume-control/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md),
[data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: incluídos. A constituição (Princípio IV) exige testes sem hardware para parsers, regras
de domínio e transporte simulado (`ControleAudioSimulado`), e teste de hardware marcado `#[ignore]`.

**Organization**: tarefas agrupadas por user story (P1 → P2 → P3). Dependências de plataforma,
tipos de domínio e backends de áudio ficam nas Phases 1 e 2.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependência pendente)
- **[Story]**: user story da spec (`US1`, `US2`, `US3`)
- Caminhos relativos à raiz do repositório; estrutura em [plan.md](./plan.md#source-code-repository-root)
- Citações de campos usam a forma `data-model.md › Entidade.campo`
- Antes de implementar, carregar a skill `ponytail`; commits pela skill `git-commit` (AGENTS.md)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: declarar dependências de áudio por plataforma no núcleo e preparar o CI Linux

- [X] T001 Adicionar `windows` (target `windows`, features mínimas `Win32_System_Com`, `Win32_Media_Audio`, `Win32_Media_Audio_Endpoints`, `Win32_Foundation`) e `libpulse-binding` (target `linux`) em `crates/hxcf-nucleo/Cargo.toml`, e acrescentar `libpulse-dev` ao `apt-get` do Linux em `.github/workflows/ci.yml` (research R1, R3)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: tipos de domínio de volume, trait `ControleAudio`, parsers puros de VID/PID e escala, transporte simulado e backends Windows/Linux

**⚠️ CRITICAL**: nenhuma user story começa antes desta fase

- [X] T002 Criar `crates/hxcf-nucleo/src/volume.rs` com `NivelVolume` (`data-model.md › NivelVolume.valor`, com `novo`, `limitar`, `de_fracao`, `valor`, `fracao`, `ajustar`), `EstadoVolume` (`data-model.md › EstadoVolume.nivel`, `data-model.md › EstadoVolume.silenciado`), `ErroAudio` (`data-model.md › ErroAudio.Indisponivel`, `data-model.md › ErroAudio.FalhaLeitura`, `data-model.md › ErroAudio.FalhaEscrita`) e `EventoAudio` (`data-model.md › EventoAudio.Atualizado`, `data-model.md › EventoAudio.Indisponivel`, `data-model.md › EventoAudio.Desabilitado`, `data-model.md › EventoAudio.Erro`) conforme `contracts/core-api.md`; testes unitários no mesmo arquivo cobrindo `0`, `100`, `101`, `de_fracao` e `ajustar` com saturação
- [X] T003 Criar `crates/hxcf-nucleo/src/audio/mod.rs` com o trait `ControleAudio` (`contracts/core-api.md`), funções puras de identificação exclusiva do HyperX Cloud Flight (`VID 0x0951` + `PID 0x16C4`/`0x1723` usando `crates/hxcf-nucleo/src/constantes.rs`, para strings de `IDeviceTopology` no Windows e `device.vendor.id`/`device.product.id` no Linux) e conversão de escala PulseAudio (`65536` ↔ `NivelVolume`, research R4); testes unitários com vetores fixos rejeitando outros modelos HyperX e outros fabricantes (FR-006) (depende de T002)
- [X] T004 [P] Criar `crates/hxcf-nucleo/src/audio/simulado.rs` com `ControleAudioSimulado`, `AlavancaAudioSimulado` e `controle_audio_simulado()` conforme `contracts/core-api.md` (atrás de `#[cfg(any(test, feature = "simulado"))]`), suportando estado inicial, mudanças externas que acordam `aguardar_mudanca`, indisponibilidade do endpoint, injeção de falha de leitura/escrita e registro de escritas (depende de T002, T003)
- [X] T005 [P] Implementar o backend Windows em `crates/hxcf-nucleo/src/audio/windows.rs` (Core Audio: `IMMDeviceEnumerator`, identificação exclusiva via `IDeviceTopology` com o parser de T003, `IAudioEndpointVolume` scalar/mute, callbacks `IAudioEndpointVolumeCallback` e `IMMNotificationClient` acordando `aguardar_mudanca`, sem `unwrap`/`expect` em I/O — research R1, R2, R4) (depende de T001, T002, T003)
- [X] T006 [P] Implementar o backend Linux em `crates/hxcf-nucleo/src/audio/linux.rs` (`libpulse-binding`: `ThreadedMainloop` + `Context`, introspect de sinks filtrando via parser de T003, conversão de escala de T003 preservando número de canais, `set_sink_volume_by_index`/`set_sink_mute_by_index`, `InterestMaskSet::SINK` acordando `aguardar_mudanca`, sem `unwrap`/`expect` em I/O — research R3, R4) (depende de T001, T002, T003)
- [X] T007 Expor `ControleAudioSistema` via `#[cfg(target_os = ...)]` em `crates/hxcf-nucleo/src/audio/mod.rs` e reexportar a API pública de volume e áudio em `crates/hxcf-nucleo/src/lib.rs` conforme `contracts/core-api.md`; confirmar `cargo test --workspace` (depende de T004, T005, T006)

**Checkpoint**: núcleo compila em Windows e Linux; tipos de volume, parsers VID/PID e `ControleAudioSimulado` testados

---

## Phase 3: User Story 1 - Ver e ajustar o volume do headset (Priority: P1) 🎯 MVP

**Goal**: exibir o volume atual (0–100%) ao abrir o app sem alterá-lo sozinho e permitir ajuste em passos de 1% (arraste em tempo real sem fila e teclado ±1%/±10%), desabilitando o controle fora de `"Conectado"` ou quando a saída de áudio estiver indisponível, com mensagens acionáveis em erro.

**Independent Test**: `cargo test --workspace` cobre `ControladorArraste`, `MonitorVolume` (FR-001, FR-002, FR-005, FR-007, FR-008) e formatação/mensagens; roteiro manual `quickstart.md` passos 1, 2, 5 e 6.

### Tests for User Story 1

- [X] T008 [US1] Escrever testes unitários de `ControladorArraste` em `crates/hxcf-nucleo/src/volume.rs`: envio imediato no primeiro movimento, limitação de 50 ms descartando valores intermediários sem fila, envio garantido do valor final em `ao_soltar`, e `cancelar()` descartando pendente ao desconectar; devem falhar antes de T010 (depende de T002)
- [X] T009 [P] [US1] Escrever testes de integração em `crates/hxcf-nucleo/tests/monitor_volume.rs` com `ControleAudioSimulado`: `iniciar()` e `atualizar_conexao(true)` fazem apenas leitura e nunca chamam `aplicar()` (FR-007); `definir_nivel` aplica em passos de 1%; `atualizar_conexao(false)` emite `EventoAudio::Desabilitado` e ignora escritas (FR-005); endpoint indisponível emite `EventoAudio::Indisponivel`; falha em `aplicar()` emite `EventoAudio::Erro` e reverte ao último estado conhecido sem repetir escrita (FR-008); devem falhar antes de T011 (depende de T007)

### Implementation for User Story 1

- [X] T010 [US1] Implementar `ControladorArraste` (`data-model.md › ControladorArraste.intervalo`, `data-model.md › ControladorArraste.ultimo_enviado`, `data-model.md › ControladorArraste.pendente`) em `crates/hxcf-nucleo/src/volume.rs` conforme `data-model.md` e research R6 (depende de T008)
- [X] T011 [US1] Implementar `MonitorVolume` (`iniciar`, `eventos`, `atualizar_conexao`, `definir_nivel`, `parar`, coalescência de comandos pendentes e reversão sem retry em erro) em `crates/hxcf-nucleo/src/volume.rs` conforme `contracts/core-api.md` (depende de T007, T009, T010)
- [X] T012 [P] [US1] Acrescentar a `crates/hxcf-aplicativo/src/tema.rs` os tokens do cartão de volume (`ALTURA_TRILHA_VOLUME`, `DIAMETRO_ALCA_VOLUME`, `OPACIDADE_DESABILITADO`, `LARGURA_VALOR_VOLUME`, `TAMANHO_BOTAO_MUDO`) conforme `DESIGN.md §6.2`, `§6.4` e `§6.7`
- [X] T013 [P] [US1] Acrescentar a `crates/hxcf-aplicativo/src/mensagens.rs` a apresentação de volume (`"60%"` / `"—"`) e as mensagens acionáveis para saída indisponível, falha de leitura e falha de escrita conforme `contracts/ui-volume.md`, com testes unitários no mesmo arquivo
- [X] T014 [US1] Integrar `MonitorVolume` em `crates/hxcf-aplicativo/src/main.rs`: iniciar `ControleAudioSistema::novo()` (degradando com segurança caso falhe, marcando o volume como indisponível com aviso acionável sem impedir conexão e bateria — FR-008), manter estado de volume e erro de áudio em `Estado`, repassar `EventoAudio` em thread dedicada e chamar `atualizar_conexao(matches!(r.estado, EstadoConexao::Conectado(_)))` no repasse do `Monitor` HID (depende de T011, T013)
- [X] T015 [US1] Desenhar o cartão **Volume** abaixo de **Bateria** em `crates/hxcf-aplicativo/src/janela.rs` conforme `DESIGN.md §6.4` e `contracts/ui-volume.md`: slider horizontal customizado (trilha 6px, preenchimento `COR_PRIMARIA_FORTE`, alça 20px, foco `VERMELHO_A200`, nome acessível `"Volume do headset"`), algarismos tabulares à direita, teclado ±1% (setas), ±10% (Page Up/Down), Home/End, `ControladorArraste` no arraste (chamando `cancelar()` se o controle ficar desabilitado durante o arraste), opacidade 40% quando desabilitado e exibição das mensagens acionáveis de erro/indisponibilidade (depende de T012, T013, T014)

**Checkpoint**: US1 completa e funcional (MVP); `cargo test --workspace` passa e o usuário vê e ajusta o volume no aplicativo

---

## Phase 4: User Story 2 - Silenciar e reativar (Priority: P2)

**Goal**: silenciar e reativar o áudio usando o mudo nativo do sistema operacional, preservando o nível anterior, reativando automaticamente ao mover o slider para > 0% e mantendo 0% distinto de silenciado.

**Independent Test**: `cargo test --workspace` cobre `aplicar_nivel`, `alternar_silenciado` e `MonitorVolume::definir_silenciado`; roteiro manual `quickstart.md` passo 3.

### Tests for User Story 2

- [X] T016 [P] [US2] Escrever testes unitários de `EstadoVolume::aplicar_nivel` e `EstadoVolume::alternar_silenciado` em `crates/hxcf-nucleo/src/volume.rs` cobrindo FR-003: silenciar preserva `nivel`, reativar restaura `nivel`, mover para > 0% enquanto silenciado reativa automaticamente, e ajustar para 0% não ativa mudo automaticamente; devem falhar antes de T018 (depende de T002)
- [X] T017 [P] [US2] Acrescentar testes de integração de mudo em `crates/hxcf-nucleo/tests/monitor_volume.rs`: `definir_silenciado(true/false)` aplica mudo nativo preservando o nível, `definir_nivel(35)` enquanto silenciado reativa automaticamente no SO, `definir_nivel(0)` mantém `silenciado == false`, e falha ao silenciar reverte sem repetir; devem falhar antes de T018 (depende de T011)

### Implementation for User Story 2

- [X] T018 [US2] Implementar `EstadoVolume::aplicar_nivel`, `EstadoVolume::alternar_silenciado` e `MonitorVolume::definir_silenciado`, e conectar `MonitorVolume::definir_nivel` a `EstadoVolume::aplicar_nivel` em `crates/hxcf-nucleo/src/volume.rs` conforme `contracts/core-api.md` e `data-model.md` (depende de T016, T017)
- [X] T019 [US2] Adicionar o botão de silenciar/reativar à esquerda do slider (área mínima 40×40px, ícone e trilha em `COR_TEXTO_DESABILITADO` quando silenciado, legenda textual `"Silenciado"` abaixo da linha, nomes acessíveis `"Silenciar áudio"` / `"Reativar áudio"`) em `crates/hxcf-aplicativo/src/janela.rs` e `crates/hxcf-aplicativo/src/mensagens.rs` conforme `contracts/ui-volume.md` (depende de T015, T018)

**Checkpoint**: US1 e US2 funcionais e testadas de forma independente

---

## Phase 5: User Story 3 - Manter sincronizado com a roda do headset (Priority: P3)

**Goal**: refletir em até 1 segundo na interface qualquer mudança de volume ou mudo feita pela roda física do headset ou por outros programas (mixer do sistema), bem como o desaparecimento/retorno da saída de áudio.

**Independent Test**: `cargo test --workspace` cobre sincronia externa sem escrita de retorno; roteiro manual `quickstart.md` passo 4.

### Tests for User Story 3

- [X] T020 [P] [US3] Acrescentar testes de integração de sincronia externa em `crates/hxcf-nucleo/tests/monitor_volume.rs`: mudança externa de volume e de mudo (simulando roda física ou mixer do SO) emite `EventoAudio::Atualizado` sem que o monitor chame `aplicar()`; desativação externa da saída emite `EventoAudio::Indisponivel` e reativação volta a `EventoAudio::Atualizado` (depende de T018)

### Implementation for User Story 3

- [X] T021 [US3] Garantir em `crates/hxcf-nucleo/src/volume.rs` e `crates/hxcf-aplicativo/src/janela.rs` que eventos externos recebidos via `aguardar_mudanca` atualizem imediatamente o valor e o estado `"Silenciado"` na UI sem reenviar comandos ao SO e sem brigar com o cursor enquanto o usuário está arrastando o slider (depende de T019, T020)

**Checkpoint**: Todas as user stories (US1, US2, US3) completas e sincronizadas

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: documentação, teste manual de hardware `#[ignore]` e verificação final em Windows e Linux

- [X] T022 [P] Atualizar `README.md` documentando o controle de volume (Windows Core Audio e Linux PipeWire/PulseAudio) e a dependência de build `libpulse-dev` no Linux
- [X] T023 [P] Adicionar teste `#[ignore]` de leitura real em `crates/hxcf-nucleo/tests/hardware.rs` usando `ControleAudioSistema::novo()` e `ler()` (somente leitura, sem alterar o volume do usuário), imprimindo nível e estado silenciado encontrados
- [ ] T024 Executar a validação completa de `specs/003-volume-control/quickstart.md` (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`) e verificar o roteiro manual em hardware real _(validação automatizada em Windows concluída; pendente compilação em Linux e roteiro manual em hardware real)_

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: sem dependências — começa imediatamente (`T001`).
- **Foundational (Phase 2)**: depende de `T001` — bloqueia todas as user stories (`T002`–`T007`).
- **User Story 1 (Phase 3 — P1)**: depende de `T007` — entrega o MVP (`T008`–`T015`).
- **User Story 2 (Phase 4 — P2)**: depende de `T011`/`T015` para integração na UI (`T016`–`T019`).
- **User Story 3 (Phase 5 — P3)**: depende de `T018`/`T019` (`T020`–`T021`).
- **Polish (Phase 6)**: depende das user stories concluídas (`T022`–`T024`).

### Parallel Opportunities

- **Phase 2**: `T002` → `T003` → `T004`, `T005` e `T006` em paralelo (arquivos distintos: `simulado.rs`, `windows.rs`, `linux.rs`).
- **Phase 3 (US1)**: `T008` e `T009` em paralelo; `T012` (`tema.rs`) e `T013` (`mensagens.rs`) em paralelo com `T010`/`T011`.
- **Phase 4 (US2)**: `T016` e `T017` em paralelo.
- **Phase 6**: `T022` (`README.md`) e `T023` (`tests/hardware.rs`) em paralelo.

---

## Parallel Example: Foundational & User Story 1

```text
# Phase 2 — backends e simulado em paralelo após T002 e T003:
T004 [P] crates/hxcf-nucleo/src/audio/simulado.rs
T005 [P] crates/hxcf-nucleo/src/audio/windows.rs
T006 [P] crates/hxcf-nucleo/src/audio/linux.rs

# Phase 3 (US1) — tokens e mensagens em paralelo com o monitor:
T012 [P] [US1] crates/hxcf-aplicativo/src/tema.rs
T013 [P] [US1] crates/hxcf-aplicativo/src/mensagens.rs
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Concluir Phase 1 (`T001`) + Phase 2 (`T002`–`T007`).
2. Concluir Phase 3 — US1 (`T008`–`T015`).
3. **PARAR e VALIDAR**: rodar `cargo test --workspace` e testar exibição, ajuste pelo slider/teclado, isolamento de dispositivo e desabilitação fora de `Conectado`.

### Incremental Delivery

1. Setup + Foundational → base de áudio multiplataforma e simulada pronta.
2. US1 (P1) → ver e ajustar volume (MVP entregável).
3. US2 (P2) → silenciar/reativar nativo + auto-reativar ao arrastar > 0%.
4. US3 (P3) → sincronia em tempo real com a roda física e o mixer do sistema.
5. Polish → `README.md`, teste `#[ignore]` em hardware e validação completa de `quickstart.md`.
