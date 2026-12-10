---

description: "Lista de tarefas da feature 001-device-connection"
---

# Tasks: Detecção e Conexão do Headset

**Input**: documentos de design em `specs/001-device-connection/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md),
[data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: incluídos. A constituição (Princípio IV) exige testes sem hardware para parsing,
montagem de comandos e transições, e testes de hardware marcados `#[ignore]`.

**Organization**: tarefas agrupadas por user story; FR-009 (iniciar com o sistema) não pertence
a nenhuma story e tem fase própria.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependência pendente)
- **[Story]**: user story da spec (US1, US2, US3)
- Caminhos relativos à raiz do repositório; estrutura em [plan.md](./plan.md#source-code-repository-root)
- Citações de campos usam a forma `data-model.md › Entidade.campo`

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: workspace, crates e CI; validar cedo o maior risco técnico (bandeja no Linux, research R11)

- [X] T001 Criar o workspace em `Cargo.toml` com membros `crates/hxcf-nucleo` e `crates/hxcf-aplicativo`, edição 2024, `resolver = "3"` e `[workspace.lints.clippy]` com `unwrap_used = "deny"` e `expect_used = "deny"` (Princípio II)
- [X] T002 Criar `crates/hxcf-nucleo/Cargo.toml` (`hidapi = { version = "2.6", default-features = false, features = ["linux-static-hidraw", "windows-native"] }`, `thiserror`, feature `simulado` vazia; `lints.workspace = true`) e `crates/hxcf-nucleo/src/lib.rs` vazio, conforme research R7
- [X] T003 [P] Criar `crates/hxcf-aplicativo/Cargo.toml` (`hxcf-nucleo` por caminho, `eframe`, `tray-icon`; `gtk` só em `cfg(target_os = "linux")`; `winreg` só em `cfg(windows)`) e `crates/hxcf-aplicativo/src/main.rs` mínimo, conforme research R11 e R15
- [X] T004 [P] Criar `.github/workflows/ci.yml` com matriz `windows-latest` + `ubuntu-latest`: instalar no Ubuntu `libudev-dev libgtk-3-dev libxdo-dev libayatana-appindicator3-dev`, depois `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
- [ ] T005 Spike: ícone na bandeja + janela `eframe` funcionando juntos, com o loop GTK em thread dedicada no Linux, em `crates/hxcf-aplicativo/src/bandeja.rs` e `crates/hxcf-aplicativo/src/main.rs`; testar em Windows, KDE e GNOME com extensão AppIndicator e registrar o resultado (e qualquer ajuste de abordagem) em `specs/001-device-connection/research.md` R11

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: tipos de domínio, protocolo e transporte abstrato de `hxcf-nucleo`, usados por todas as stories

**⚠️ CRITICAL**: nenhuma story começa antes desta fase

- [X] T006 [P] Criar `crates/hxcf-nucleo/src/constantes.rs` com VID `0x0951`, PIDs `0x16C4`/`0x1723`, usage pages `0xFF53`/usage `0x0303`, `0xFFC0`, `0x000C`, bytes de `CONSULTA_STATUS` e dos eventos `64 01`/`64 03`; cada constante com comentário citando a fonte S1–S3 (URL e arquivo, da lista no topo de research.md)
- [X] T007 [P] Criar `crates/hxcf-nucleo/src/erro.rs` com `ErroDispositivo` (`thiserror`) e as variantes de `data-model.md › ErroDispositivo` (`PermissaoNegada { caminho }`, `Ocupado { caminho }`, `Desconectado`, `Hid(String)`)
- [X] T008 [P] Criar `crates/hxcf-nucleo/src/modelo.rs` com `Modelo` (`data-model.md › Modelo.CloudFlightAntigo`, `Modelo.CloudFlightNovo`; `de_ids`, `nome`), `DispositivoId` opaco e `Dispositivo` com `data-model.md › Dispositivo.id`, `Dispositivo.modelo`, `Dispositivo.numero_serie`, `Dispositivo.caminho_status`, `Dispositivo.caminho_eventos`; testes unitários no mesmo arquivo: só os dois PIDs são aceitos, outro PID HyperX (`0x0951`) e outro VID retornam `None` (FR-006)
- [X] T009 [P] Criar `crates/hxcf-nucleo/src/estado.rs` com `EstadoConexao` (os 5 estados de `data-model.md › EstadoConexao`), `Retrato` (`data-model.md › Retrato.estado`, `Retrato.receptores_extras`) e `EventoConexao` (`data-model.md › EventoConexao.Estado`, `EventoConexao.Aviso`)
- [X] T010 Criar `crates/hxcf-nucleo/src/protocolo.rs` com `CONSULTA_STATUS` (20 bytes, de `constantes`), enum `Relatorio` (`Ligado`, `Desligado`, `RespostaStatus`) e `interpretar(&[u8]) -> Option<Relatorio>` conforme `data-model.md › Relatórios brutos` (resposta de status só com 15 ou 20 bytes); bytes brutos não saem do módulo (depende de T006)
- [X] T011 Testes unitários em `crates/hxcf-nucleo/src/protocolo.rs` com vetores fixos: `64 01`, `64 03`, resposta de 15 e de 20 bytes, buffer vazio, 1 byte, 14 bytes, `65 04` (mudo, ignorado nesta feature) e bytes desconhecidos → `None`; `CONSULTA_STATUS` igual a `21 FF 05` + 17×`00` (depende de T010)
- [X] T012 Criar `crates/hxcf-nucleo/src/transporte/mod.rs` com os traits `Transporte` e `Canal` e a struct `EntradaHid` exatamente como em `contracts/core-api.md` (depende de T007)
- [X] T013 Criar `crates/hxcf-nucleo/src/transporte/simulado.rs` com `TransporteSimulado` (ativo em `cfg(test)` ou feature `simulado`): lista de entradas programável e alterável entre varreduras, resultado de `abrir` por caminho (ok, `PermissaoNegada`, `Ocupado`), respostas e eventos programados, remoção no meio de uma leitura, e registro de todas as escritas para asserções (depende de T012)
- [X] T014 Atualizar `crates/hxcf-nucleo/src/lib.rs` com os módulos e reexportando somente a API pública de `contracts/core-api.md` (depende de T006–T013)

**Checkpoint**: `cargo test -p hxcf-nucleo` passa; tipos e transporte simulado prontos

---

## Phase 3: User Story 1 - Ver se o headset está conectado (Priority: P1) 🎯 MVP

**Goal**: ao abrir o app, ver em até 2 s "Conectado", "Headset desligado ou fora de alcance" ou "Headset não encontrado", com o nome do dispositivo e a ação a tomar.

**Independent Test**: quickstart M1, M2, M3 e M8a; `cargo test` cobre as mesmas situações com `TransporteSimulado`.

### Tests for User Story 1

- [X] T015 [P] [US1] Testes de inicialização em `crates/hxcf-nucleo/tests/monitor_inicio.rs` com `TransporteSimulado`: sem entradas → `NaoEncontrado`; receptor + resposta → `Conectado` com `Modelo` correto; receptor sem resposta → `HeadsetDesligado` dentro de `tempo_limite_consulta`; PID HyperX não suportado → `NaoEncontrado`; exatamente uma `CONSULTA_STATUS` escrita; falha de escrita → `HeadsetDesligado` + `EventoConexao::Aviso` e nenhuma nova escrita (FR-008); com `ConfigMonitor` padrão, o primeiro `EventoConexao::Estado` chega em ≤ 2 s após `Monitor::iniciar` com o receptor presente e o headset respondendo, e também sem resposta (SC-001)
- [X] T016 [P] [US1] Testes de agrupamento e escolha do receptor em `crates/hxcf-nucleo/tests/monitor_receptores.rs`: várias coleções do mesmo receptor contam como um (`data-model.md › Retrato.receptores_extras` = 0); `data-model.md › Dispositivo.caminho_eventos` é `None` quando o caminho é igual a `Dispositivo.caminho_status` (um só canal aberto); dois receptores, só o B responde → B ativo e `receptores_extras` = 1; nenhum responde → primeiro em ordem de enumeração; candidatos não escolhidos não recebem escritas depois da escolha

### Implementation for User Story 1

- [X] T017 [US1] Implementar o agrupamento de `EntradaHid` em `Dispositivo` (research R4) em `crates/hxcf-nucleo/src/monitor.rs`: uma entrada `0xFF53` por receptor, associação por `data-model.md › Dispositivo.numero_serie`, preenchimento de `Dispositivo.id`, `Dispositivo.caminho_status` e `Dispositivo.caminho_eventos` (regra do caminho igual)
- [X] T018 [P] [US1] Implementar `TransporteHidapi` em `crates/hxcf-nucleo/src/transporte/hidapi.rs`: `novo()`, `enumerar()` mapeando `DeviceInfo` para `EntradaHid` (usage page, usage, série, caminho), `abrir()` via `open_path`, e `Canal` com `write`/`read_timeout` (timeout → `Ok(None)`); erros não mapeados → `ErroDispositivo::Hid` (permissão e ocupado ficam em US3); sem `unwrap`/`expect`
- [X] T019 [US1] Implementar `Monitor::iniciar`, `eventos`, `retrato` e `parar` e `ConfigMonitor` (padrões 1 s / 1 s / `None`) em `crates/hxcf-nucleo/src/monitor.rs`: thread própria, enumeração imediata (research R6), escolha do receptor ativo conforme `data-model.md › Escolha do receptor ativo`, abertura de um ou dois canais, uma `CONSULTA_STATUS` por candidato, emissão do `Retrato` inicial (depende de T017)
- [X] T020 [US1] Criar `crates/hxcf-nucleo/tests/hardware.rs` com testes `#[ignore]`: enumerar e imprimir todas as entradas do receptor (VID, PID, usage page, usage, série, caminho) para confirmar research R3/R4, abrir e receber resposta à consulta em < 1 s; documentar como rodar no topo do arquivo (depende de T018)
- [X] T021 [P] [US1] Criar `crates/hxcf-aplicativo/src/mensagens.rs` com título, ação e ícone por `EstadoConexao`, textos dos avisos e da linha de `receptores_extras`, exatamente como em `contracts/ui-mensagens.md`; teste no mesmo arquivo: todo estado tem título não vazio e todo estado exceto `Conectado` e todo aviso tem ação não vazia (FR-007)
- [X] T022 [US1] Criar `crates/hxcf-aplicativo/src/janela.rs`: janela `eframe` com título do estado, nome do modelo (`Modelo::nome`), ação e linha de receptores extras, usando só `mensagens.rs` (depende de T021)
- [X] T023 [US1] Completar `crates/hxcf-aplicativo/src/bandeja.rs` a partir do spike T005: ícone por estado, tooltip com o título, clique reabre a janela, fechar a janela esconde na bandeja; sem bandeja disponível a janela basta e fechá-la encerra o app (research R11)
- [X] T024 [US1] Ligar tudo em `crates/hxcf-aplicativo/src/main.rs`: criar `TransporteHidapi` e `Monitor`, abrir a janela ao iniciar, repassar `EventoConexao` para janela e bandeja e chamar `request_repaint`; erro em `TransporteHidapi::novo` vira mensagem acionável na janela (depende de T019, T022, T023)

**Checkpoint**: US1 funciona sozinha; M1–M3 e M8a passam em Windows e Linux (com regra udev)

---

## Phase 4: User Story 2 - Reagir a conexão e desconexão em tempo real (Priority: P2)

**Goal**: o estado exibido muda sozinho em até 5 s quando o receptor é conectado/removido ou o headset é ligado/desligado/sai de alcance.

**Independent Test**: quickstart M4, M5, M6, M8b, M8c e M10b, repetindo M4–M6 cinco vezes.

### Tests for User Story 2

- [X] T025 [P] [US2] Testes em `crates/hxcf-nucleo/tests/monitor_tempo_real.rs` com `TransporteSimulado` e intervalos curtos (ms): receptor inserido/removido entre varreduras; `64 03` → `HeadsetDesligado`; `64 01` → uma consulta → `Conectado`; remoção no meio da leitura → `NaoEncontrado` + `Aviso(Desconectado)`; receptor ativo mantido quando outro aparece; ativo removido com outro presente → troca de receptor; `EventoConexao::Estado` só é emitido quando o `Retrato` muda; `intervalo_consulta_periodica = Some(_)` → uma consulta por ciclo só em `Conectado` e sem resposta → `HeadsetDesligado`; `None` → nenhuma consulta periódica

### Implementation for User Story 2

- [X] T026 [US2] Implementar a varredura periódica em `crates/hxcf-nucleo/src/monitor.rs` a cada `ConfigMonitor::intervalo_varredura`: detectar receptores novos e removidos, manter o ativo, reescolher quando o ativo some (`data-model.md › Escolha do receptor ativo`) e emitir evento só em mudança
- [X] T027 [US2] Implementar a leitura de eventos em `crates/hxcf-nucleo/src/monitor.rs`: rotear relatórios com `protocolo::interpretar` no canal único ou nos dois canais; `64 03` → `HeadsetDesligado`; `64 01` → uma `CONSULTA_STATUS`; erro de leitura → `ErroDispositivo::Desconectado` e transição de `data-model.md › Transições` (depende de T026)
- [X] T028 [US2] Implementar a consulta periódica opcional em `crates/hxcf-nucleo/src/monitor.rs` com `ConfigMonitor::intervalo_consulta_periodica` (só em `Conectado`, uma por ciclo, sem retry; exceção de FR-008) (depende de T027)
- [X] T029 [US2] Mostrar `EventoConexao::Aviso` em `crates/hxcf-aplicativo/src/janela.rs` como aviso que some na próxima mudança de estado, com texto de `contracts/ui-mensagens.md`, e garantir que janela e tooltip da bandeja atualizam a cada evento sem ação do usuário
- [X] T030 [US2] Verificação em hardware (manual): desligar o headset pelo botão e afastá-lo até perder o sinal, observando se chega `64 03` (usar `crates/hxcf-nucleo/tests/hardware.rs` ou o app); registrar o resultado em `specs/001-device-connection/research.md` R5 e definir o padrão de `ConfigMonitor::intervalo_consulta_periodica` em `crates/hxcf-nucleo/src/monitor.rs` (`None` se o evento chega, `Some(4 s)` se não)

**Checkpoint**: US1 e US2 funcionam; M4–M6, M8b, M8c e M10b passam

---

## Phase 5: User Story 3 - Entender problemas de permissão (Priority: P3)

**Goal**: no Linux sem a regra udev, mostrar "Sem permissão para acessar o headset" com o passo de correção, nunca "não encontrado"; com outro programa segurando o receptor, mostrar "Ocupado".

**Independent Test**: quickstart M7 (Linux, sem regra udev) e M9 (Windows, software oficial aberto).

### Tests for User Story 3

- [X] T031 [P] [US3] Testes em `crates/hxcf-nucleo/tests/monitor_acesso.rs` com `TransporteSimulado`: `abrir` → `PermissaoNegada` → `SemPermissao` sem nenhuma escrita; `abrir` → `Ocupado` → `Ocupado` sem escrita; na varredura seguinte, com acesso liberado → abre, consulta e chega a `Conectado`; candidato sem permissão só vira ativo se nenhum outro receptor abrir

### Implementation for User Story 3

- [X] T032 [US3] Em `crates/hxcf-nucleo/src/transporte/hidapi.rs`, sob `#[cfg(target_os = "linux")]`, antes de abrir via hidapi tentar `std::fs::OpenOptions` leitura+escrita no caminho: `io::ErrorKind::PermissionDenied` → `ErroDispositivo::PermissaoNegada`, `EBUSY` → `ErroDispositivo::Ocupado` (research R8, R10)
- [X] T033 [US3] Em `crates/hxcf-nucleo/src/transporte/hidapi.rs`, sob `#[cfg(windows)]`, quando `open_path` falhar, obter o código Win32 a partir do `HidError` do backend `windows-native` (inspecionar as variantes disponíveis na versão usada) ou, se o erro não trouxer o código, de `std::io::Error::last_os_error()` logo após a falha; mapear `ERROR_SHARING_VIOLATION` (32) para `ErroDispositivo::Ocupado`; demais → `Hid`. Se nenhum caminho expuser o código de forma confiável, manter `Hid` e registrar a limitação em research.md R10 (research R10) (depende de T032, mesmo arquivo)
- [X] T034 [US3] Em `crates/hxcf-nucleo/src/monitor.rs`, nos estados `SemPermissao`/`Ocupado`, tentar só reabrir a cada varredura (nunca escrever) e aplicar a regra de candidato de `data-model.md › Escolha do receptor ativo`
- [X] T035 [P] [US3] Criar `empacotamento/linux/70-hxcf.rules` com as duas linhas `TAG+="uaccess"` de research R9
- [X] T036 [P] [US3] Escrever a seção "Linux: permissão de acesso" em `README.md` com os comandos de instalação da regra (research R9 / quickstart §3), que é o passo citado pela mensagem de `SemPermissao`

**Checkpoint**: todas as stories funcionam; M7 e M9 passam

---

## Phase 6: Iniciar com o sistema (FR-009)

**Goal**: opção "Iniciar com o sistema", desligada por padrão, sem admin, persistida na própria entrada do SO; ao iniciar pelo login o app abre só na bandeja.

**Independent Test**: quickstart M12, M13 e M14 em Windows e Linux.

- [X] T037 Implementar `crates/hxcf-aplicativo/src/inicio_automatico.rs` conforme `data-model.md › InicioAutomatico.ativado`, `InicioAutomatico.Padrão`, `InicioAutomatico.Windows`, `InicioAutomatico.Linux`, `InicioAutomatico.Ativar`, `InicioAutomatico.Desativar` e `InicioAutomatico.Falha` (`ErroInicioAutomatico` tipado), com implementação por `cfg` (research R15); as funções recebem o diretório base (Linux) ou o nome do valor (Windows) para teste
- [X] T038 Testes em `crates/hxcf-aplicativo/src/inicio_automatico.rs`: no Linux, ativar/ler/desativar num diretório temporário e conferir `Exec` com `--bandeja`; no Windows, com um nome de valor exclusivo de teste em `HKCU\...\Run`, removido ao final; desativar sem entrada não é erro (depende de T037)
- [X] T039 Adicionar a caixa "Iniciar com o sistema" em `crates/hxcf-aplicativo/src/janela.rs`: lê o estado do SO ao abrir a janela, ativa/desativa ao clicar e, em erro, mostra a mensagem de `contracts/ui-mensagens.md` e volta ao estado real (depende de T037)
- [X] T040 Tratar o argumento `--bandeja` em `crates/hxcf-aplicativo/src/main.rs`: com bandeja disponível, iniciar sem abrir a janela; sem bandeja, abrir a janela normalmente (research R15)

**Checkpoint**: M12–M14 passam

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T041 [P] Completar `README.md`: o que é o HXCF, modelos suportados (PIDs), pré-requisitos de build por SO, como rodar, opção de início automático e a garantia de que nada é enviado pela rede
- [X] T042 [P] Auditoria de segurança do dispositivo em `crates/hxcf-nucleo/src/`: confirmar que `Canal::escrever` só é chamado com `protocolo::CONSULTA_STATUS`, que nenhuma escrita é repetida após falha e que não há `unwrap`/`expect` (Princípios II e III); corrigir o que encontrar
- [ ] T043 Garantir CI verde nas duas plataformas (`.github/workflows/ci.yml`): `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`
- [ ] T044 Rodar o roteiro manual completo de `specs/001-device-connection/quickstart.md` (M1–M14, M10b, M11) em Windows e Linux e registrar SO, PID e resultados na descrição do PR (SC-004)

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: sem dependências; T005 (spike da bandeja) deve terminar antes de T023
- **Foundational (Phase 2)**: depende de T001–T002; bloqueia todas as stories
- **US1 (Phase 3)**: depende da Phase 2
- **US2 (Phase 4)**: depende de T019 (o monitor de US1); estende `monitor.rs`
- **US3 (Phase 5)**: depende da Phase 2 e de T018/T019 (`hidapi.rs` e `monitor.rs` existentes)
- **FR-009 (Phase 6)**: depende de T022 e T024 (janela e `main.rs`); independe de US2/US3
- **Polish (Phase 7)**: depois de todas as fases desejadas

### User Story Dependencies

- **US1 (P1)**: só da Phase 2
- **US2 (P2)**: usa o `Monitor` de US1; testável sozinha com `TransporteSimulado`
- **US3 (P3)**: usa transporte e monitor de US1; testável sozinha com `TransporteSimulado`

### Within Each User Story

- Testes escritos primeiro e falhando antes da implementação
- `monitor.rs` é um arquivo só: T017 → T019 → T026 → T027 → T028 → T034 em sequência
- `hidapi.rs`: T018 → T032 → T033 em sequência
- `janela.rs`: T022 → T029 → T039 em sequência

### Parallel Opportunities

- Setup: T003 e T004 em paralelo depois de T001
- Foundational: T006, T007, T008, T009 em paralelo; depois T010 e T012 em paralelo
- US1: T015, T016, T018, T021 em paralelo; T020 depois de T018
- US3: T035 e T036 em paralelo com T031–T034
- Phase 6 pode ser feita em paralelo com US2/US3 por outra pessoa (arquivos do app, exceto `janela.rs`, que exige coordenação com T029)

---

## Parallel Example: User Story 1

```text
Task: "T015 Testes de inicialização em crates/hxcf-nucleo/tests/monitor_inicio.rs"
Task: "T016 Testes de agrupamento e escolha do receptor em crates/hxcf-nucleo/tests/monitor_receptores.rs"
Task: "T018 TransporteHidapi em crates/hxcf-nucleo/src/transporte/hidapi.rs"
Task: "T021 Mensagens em crates/hxcf-aplicativo/src/mensagens.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 1 (com o spike T005 validando a bandeja no Linux)
2. Phase 2
3. Phase 3 (US1)
4. **Parar e validar**: M1–M3 e M8a em Windows e Linux (com regra udev instalada manualmente)

### Incremental Delivery

1. Setup + Foundational
2. US1 → MVP: estado correto ao abrir o app
3. US2 → atualização em tempo real (inclui a verificação de hardware T030)
4. US3 → mensagens de permissão e ocupado, regra udev
5. FR-009 → início automático
6. Polish → auditoria, CI, roteiro manual completo

---

## Notes

- [P] = arquivos diferentes, sem dependência pendente
- Itens marcados **Inferência** em research.md (R3, R4, R5, R10) são confirmados por T020, T030 e T044; se algum falhar, atualizar research.md antes de mudar o código
- Nenhuma tarefa envia comando de alteração ao headset (FR-008, Princípio III)
- Commit após cada tarefa ou grupo lógico
