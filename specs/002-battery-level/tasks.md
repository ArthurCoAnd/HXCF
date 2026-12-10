---

description: "Lista de tarefas da feature 002-battery-level"
---

# Tasks: Nível de Bateria

**Input**: documentos de design em `specs/002-battery-level/`

**Prerequisites**: [plan.md](./plan.md), [spec.md](./spec.md), [research.md](./research.md),
[data-model.md](./data-model.md), [contracts/](./contracts/), [quickstart.md](./quickstart.md)

**Tests**: incluídos. A constituição (Princípio IV) exige testes sem hardware para parsing e
para as regras, e testes de hardware marcados `#[ignore]`.

**Organization**: tarefas agrupadas por user story. Tipos, protocolo e preferências são
compartilhados e ficam na Phase 2.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: pode rodar em paralelo (arquivos diferentes, sem dependência pendente)
- **[Story]**: user story da spec (US1, US2, US3)
- Caminhos relativos à raiz do repositório; estrutura em [plan.md](./plan.md#source-code-repository-root)
- Citações de campos usam a forma `data-model.md › Entidade.campo`
- Antes de implementar, carregar a skill `ponytail`; commits pela skill `git-commit` (AGENTS.md)

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: dependência nova e validação cedo do maior risco (notificação nativa, research R7)

- [X] T001 Adicionar `notify-rust = "4"` a `crates/hxcf-aplicativo/Cargo.toml`, escolhendo as features que evitam dependências desnecessárias no Linux (zbus x dbus) conforme research R7; confirmar que `cargo build --workspace` e o CI (`.github/workflows/ci.yml`) continuam passando em Windows e Linux, e acrescentar ao CI os pacotes apt que faltarem
- [ ] T002 Spike: mostrar uma notificação de teste com `notify-rust` a partir de `crates/hxcf-aplicativo/src/main.rs` (código temporário, removido ao final), em Windows, KDE e GNOME; registrar em `specs/002-battery-level/research.md` R7 o remetente exibido no Windows (AppUserModelID), o comportamento sem servidor de notificações no Linux e a configuração de features escolhida (depende de T001) _(Windows: ok, toast aparece atribuído ao PowerShell. GNOME/KDE: pendente, ver T036/M10.)_

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: tipos de bateria, conversão, interpretação dos bytes, novo campo do `Retrato`, transporte simulado e preferências, usados por todas as stories

**⚠️ CRITICAL**: nenhuma story começa antes desta fase

- [X] T003 [P] Acrescentar a `crates/hxcf-nucleo/src/constantes.rs` as constantes de `data-model.md › Constantes novas` (`LIMITE_CARREGANDO_MV`, `LIMITE_CHEIO_MV`, `LIMITE_LINEAR_MV`, `COEFICIENTES_CURVA` em `f64`, `FATOR_LINEAR`, `BYTE_ALTO_VALIDOS`, `BYTE_ALTO_CARGA`), cada uma com comentário citando a fonte (S1/S3) e, para as da S3, a nota de licença GPL-3.0 e "reimplementado, sem código copiado" (research R1)
- [X] T004 Criar `crates/hxcf-nucleo/src/bateria.rs` com `NivelBateria` (`data-model.md › NivelBateria.valor`, com `novo` e `valor()`), `EstadoCarga` (`data-model.md › EstadoCarga.Descarregando`, `EstadoCarga.Carregando`, `EstadoCarga.Completo`) e `Bateria` (`data-model.md › Bateria.nivel`, `Bateria.carga`), com as derivações de `contracts/core-api.md`; testes unitários no mesmo arquivo: `novo(0)`, `novo(100)` aceitos, `novo(101)` e `novo(255)` → `None` (depende de T003)
- [X] T005 Testes unitários em `crates/hxcf-nucleo/src/bateria.rs` para a função de conversão mV → % com todos os vetores da tabela de research R2 (3584, 3648, 3649, 3700, 3800, 3900, 3950, 3975, 3976, 4107) e a borda 0 mV; devem falhar antes de T006 (depende de T004)
- [X] T006 Implementar em `crates/hxcf-nucleo/src/bateria.rs` a função `pub(crate)` de conversão mV → % conforme research R2: ramos na ordem da research, cálculo em `f64`, `f64::round`, limite 0–100, sem `unwrap`/`expect` (depende de T005)
- [X] T007 Em `crates/hxcf-nucleo/src/protocolo.rs`, criar `LeituraStatus` (`data-model.md › LeituraStatus.Nivel`, `LeituraStatus.Carregando`, `LeituraStatus.CheioSemCarregar`, `LeituraStatus.ForaDaFaixa`), mudar `Relatorio::RespostaStatus` para `RespostaStatus(LeituraStatus)` e classificar os bytes 3–4 conforme research R3 e R4 (byte alto fora de `BYTE_ALTO_VALIDOS` → `ForaDaFaixa`; `0x10` e mV > 4107 → `Carregando`; `0x10` e mV ≤ 4107 → `CheioSemCarregar`; senão `Nivel` pela conversão de T006); atualizar os testes existentes e acrescentar vetores: `0x0E00`, `0x0F0F`, `0x100B`, `0x100C`, `0x1013`, byte alto `0x00`, `0x0D`, `0x11`, `0xFF`, e resposta de 15 bytes (depende de T006)
- [X] T008 Em `crates/hxcf-nucleo/src/estado.rs`, acrescentar `data-model.md › Retrato.bateria` (`Option<Bateria>`); em `crates/hxcf-nucleo/src/monitor.rs`, acrescentar `data-model.md › ConfigMonitor.carga_completa_experimental` (padrão `false`, `ConfigMonitor.intervalo_consulta_periodica` continua `None` no `Default`), por ora preenchendo `bateria: None` em `retrato()` e adaptando os `match` em `Relatorio::RespostaStatus(_)`; reexportar `Bateria`, `NivelBateria` e `EstadoCarga` em `crates/hxcf-nucleo/src/lib.rs` e ajustar `config_rapida()` em `crates/hxcf-nucleo/tests/comum/mod.rs`; `cargo test --workspace` volta a passar (depende de T004, T007)
- [X] T009 Em `crates/hxcf-nucleo/src/transporte/simulado.rs`, tornar programável a resposta à consulta por caminho (bytes 3–4, ex.: `ControleSimulado::definir_resposta(caminho, [b3, b4])`), mantendo `[0x0F; 20]` como padrão para não mudar os testes da 001; acrescentar em `crates/hxcf-nucleo/tests/comum/mod.rs` um helper que monta a resposta de 20 bytes a partir de milivolts (depende de T008, que também altera `tests/comum/mod.rs`)
- [X] T010 [P] Criar `crates/hxcf-aplicativo/src/preferencias.rs` com `Preferencias` (`data-model.md › Preferencias.aviso_bateria_baixa`, `Preferencias.carga_completa_experimental`) e `ErroPreferencias` (`thiserror`): caminho por `#[cfg(target_os)]` (`%APPDATA%\HXCF\preferencias.conf`; `$XDG_CONFIG_HOME/hxcf/preferencias.conf` com padrão `~/.config/hxcf/`), leitura `chave=valor` com `sim`/`nao` e gravação do arquivo inteiro, conforme research R8; funções recebem o diretório base para teste; testes no mesmo arquivo com diretório temporário: arquivo ausente, linha inválida, valor desconhecido e chave repetida → padrões/última válida; gravar e reler; diretório inexistente é criado

**Checkpoint**: `cargo test --workspace` passa; a conversão e a interpretação estão testadas com vetores fixos

---

## Phase 3: User Story 1 - Ver a carga atual da bateria (Priority: P1) 🎯 MVP

**Goal**: ao abrir o app com o headset ligado, ver a porcentagem de bateria em ≤ 3 s, atualizada a cada 5 s, sem piscar, e nenhum valor quando o headset não está conectado.

**Independent Test**: quickstart M1 e M2; `cargo test` cobre leitura inicial, atualização periódica, FR-006 e o filtro FR-008 com `TransporteSimulado`.

### Tests for User Story 1

- [X] T011 [US1] Testes unitários de `FiltroExibicao` em `crates/hxcf-nucleo/src/bateria.rs` com as linhas `ForaDaFaixa` e `Nivel(n)` de `data-model.md › Filtro de exibição` e os seis vetores da tabela "exibido inicialmente 42%"; devem falhar antes de T013 (depende de T006)
- [X] T012 [P] [US1] Testes de integração em `crates/hxcf-nucleo/tests/monitor_bateria.rs` com `TransporteSimulado` e respostas descarregando (T009): o primeiro `Retrato` `Conectado` já traz `bateria` com o nível esperado (SC-001); com `intervalo_consulta_periodica = Some(100 ms)`, exatamente uma `CONSULTA_STATUS` por ciclo em `Conectado` e nenhuma reenviada após falha de escrita (FR-002, FR-007); `bateria = None` em `HeadsetDesligado` (sem resposta e evento `64 03`), `NaoEncontrado`, `SemPermissao` e `Ocupado` (FR-006, `data-model.md › Retrato.bateria`); resposta `ForaDaFaixa` mantém o valor e o estado `Conectado`; resposta recebida pelo `ler_eventos` (enviada sem consulta) também atualiza `bateria`; queda de 42 → 41 só aparece após duas leituras; depois de desligar e religar o headset, a primeira leitura aparece direto mesmo se maior (FR-008, clarificação)

### Implementation for User Story 1

- [X] T013 [US1] Implementar `FiltroExibicao` em `crates/hxcf-nucleo/src/bateria.rs` (`data-model.md › FiltroExibicao.exibido`, `FiltroExibicao.abaixo_seguidas`) para as leituras `ForaDaFaixa` e `Nivel(n)`, conforme `data-model.md › Filtro de exibição` (as linhas de carga ficam para a US2) (depende de T011)
- [X] T014 [US1] Em `crates/hxcf-nucleo/src/monitor.rs`, fazer `consultar()` devolver a `LeituraStatus` recebida e tratar toda resposta de status em um único método `registrar_leitura`, chamado nos quatro pontos de research R6 (escolha do receptor, reconsulta após `64 01`, consulta periódica, `ler_eventos`); criar o `FiltroExibicao` ao entrar em `Conectado`, descartá-lo ao sair e montar `data-model.md › Retrato.bateria` só no ramo `Conectado` (FR-006 por construção); emitir `Retrato` quando `bateria` mudar (depende de T008, T009, T013)
- [X] T015 [US1] Em `crates/hxcf-aplicativo/src/main.rs`, iniciar o monitor com `data-model.md › ConfigMonitor.intervalo_consulta_periodica` = `Some(5 s)` (research R5), mantendo os outros campos do `Default` (depende de T014)
- [X] T016 [P] [US1] Acrescentar a `crates/hxcf-aplicativo/src/tema.rs` os tokens do cartão de bateria que faltarem (DESIGN.md §6.3 e paleta: `TEXTO_DESTAQUE`, `VERMELHO_A400`, `VERMELHO_A200`, espessura do anel 8 px, `COR_AVISO`), sem valores soltos fora de `tema.rs` (Princípio VII)
- [X] T017 [P] [US1] Acrescentar a `crates/hxcf-aplicativo/src/mensagens.rs` uma função que transforma `Option<Bateria>` em texto do centro ("`n`%" ou "—"), tom do anel e linha abaixo, para as linhas `bateria = None` e `Descarregando` de `contracts/ui-bateria.md`; testes no mesmo arquivo: `None` → "—"; 16% → tom normal, sem linha; 15% e 6% → `COR_AVISO` + "Bateria baixa"; 5% → `VERMELHO_A400` + "Bateria baixa"; 100% → "100%"
- [X] T018 [US1] Em `crates/hxcf-aplicativo/src/janela.rs`, desenhar o cartão "Bateria" logo abaixo de "Conexão" conforme DESIGN.md §6.3 e `contracts/ui-bateria.md`: anel circular com `Painter` (trilha + preenchimento proporcional), porcentagem no centro em `TEXTO_DESTAQUE` com algarismos tabulares, cores de T017; sem leitura, "—" e só a trilha; nunca mostrar valor antigo (depende de T016, T017)
- [X] T019 [US1] Acrescentar a `crates/hxcf-nucleo/tests/hardware.rs` dois testes `#[ignore]`, usando só a API pública: (a) abrir a coleção de status pelo `Transporte` público, escrever a consulta documentada `21 FF 05` + 17×`00` (literal, com comentário apontando para `CONSULTA_STATUS` em `constantes.rs`; é a única escrita), ler a resposta e imprimir os bytes 3–4 e os milivolts; (b) iniciar o `Monitor` com `Some(5 s)`, esperar `Conectado` e imprimir `Retrato::bateria`, verificando que o nível está entre 0 e 100. Os dois resultados vão para o PR (research R2–R4). Como os dois abrem o mesmo receptor, atualizar o comentário de uso no topo do arquivo para rodar com `-- --ignored --test-threads=1` (depende de T014) _(O `0x1723` não tem `FF53/0303`; o status fica em `FF90/0303`, ver research R4 › Achado em hardware e research R4 da 001.)_

**Checkpoint**: US1 funcional; quickstart M1 e M2 passam em Windows e Linux

---

## Phase 4: User Story 2 - Saber se o headset está carregando (Priority: P2)

**Goal**: mostrar "Carregando" em ≤ 10 s ao conectar o cabo, 100% sem rótulo para o padrão "100%, sem carregar" e, só com a flag experimental, "Carga completa".

**Independent Test**: quickstart M3, M4 e M5; `cargo test` cobre carregando, cheio sem carregar com e sem flag, e o reinício do filtro ao fim da carga.

### Tests for User Story 2

- [X] T020 [US2] Testes unitários em `crates/hxcf-nucleo/src/bateria.rs` para as linhas `Carregando` e `CheioSemCarregar` de `data-model.md › Filtro de exibição`: `Carregando` → `{ Carregando, None }`; `CheioSemCarregar` sem flag → igual a `Nivel(100)` (inclusive vindo de `Carregando`); com flag → `{ Completo, Some(100) }`; vetor "Carregando, 60 → 60"; depois de `Completo`, `Nivel(n)` aparece direto (depende de T013)
- [X] T021 [P] [US2] Testes de integração em `crates/hxcf-nucleo/tests/monitor_bateria_carga.rs` com `TransporteSimulado`: resposta `0x100C` → `bateria.carga = Carregando` e `nivel = None` no próximo ciclo; `0x1005` com `data-model.md › ConfigMonitor.carga_completa_experimental` = `false` → 100% `Descarregando`, nunca `Completo` (garantia 5 de `contracts/core-api.md`); com `true` → `Completo`; ao passar de `Carregando` para `0x0F80`, o nível aparece direto

### Implementation for User Story 2

- [X] T022 [US2] Completar `FiltroExibicao` em `crates/hxcf-nucleo/src/bateria.rs` com as linhas `Carregando` e `CheioSemCarregar` de `data-model.md › Filtro de exibição`, recebendo o valor de `data-model.md › ConfigMonitor.carga_completa_experimental` na criação (depende de T020)
- [X] T023 [US2] Em `crates/hxcf-nucleo/src/monitor.rs`, passar `data-model.md › ConfigMonitor.carga_completa_experimental` ao criar o `FiltroExibicao` (depende de T014, T022)
- [X] T024 [US2] Em `crates/hxcf-aplicativo/src/main.rs`, ler `Preferencias` (T010) ao iniciar e passar `data-model.md › Preferencias.carga_completa_experimental` para `ConfigMonitor.carga_completa_experimental`; preferências ilegíveis usam os padrões sem erro (depende de T010, T015)
- [X] T025 [US2] Estender em `crates/hxcf-aplicativo/src/mensagens.rs` a apresentação da bateria com as linhas `Carregando` ("—", só a trilha, "Carregando") e `Completo` ("100%", anel cheio, "Carga completa") de `contracts/ui-bateria.md`, com testes no mesmo arquivo (depende de T017)
- [X] T026 [US2] Em `crates/hxcf-aplicativo/src/janela.rs`, mostrar a linha de carga sob o anel com o ícone de raio animado de forma sutil para "Carregando" e o texto "Carga completa" (DESIGN.md §6.3); animação só enquanto `Carregando`, com `request_repaint_after` (depende de T018, T025)

**Checkpoint**: US1 e US2 funcionam; quickstart M3–M5 executados e registrados

---

## Phase 5: User Story 3 - Ser avisado de bateria baixa (Priority: P3)

**Goal**: uma notificação nativa por descarga ao chegar a 15%, mesmo com a janela escondida, com rearme por carga ou por valor ≥ 20%, e opção para desligar.

**Independent Test**: quickstart M6–M9; `cargo test` cobre a máquina de estados com os vetores do data-model e a persistência da preferência.

### Tests for User Story 3

- [X] T027 [P] [US3] Testes unitários em `crates/hxcf-aplicativo/src/aviso_bateria.rs` com todos os vetores de `data-model.md › Aviso de bateria baixa` (inclusive "15, None, 90, 15 → 2" e "15, None, 17, 15 → 1") e com a preferência desligada (0 avisos, e religar não dispara aviso retroativo); devem falhar antes de T028

### Implementation for User Story 3

- [X] T028 [US3] Implementar `AvisoBateria` em `crates/hxcf-aplicativo/src/aviso_bateria.rs` conforme a tabela de transições de `data-model.md › Aviso de bateria baixa` (`LIMITE_AVISO = 15`, `LIMITE_REARME = 20`), lógica pura: `observar(Option<&Bateria>, aviso_ligado: bool) -> bool` (`true` = notificar) (depende de T027)
- [X] T029 [P] [US3] Criar `crates/hxcf-aplicativo/src/notificacao.rs` com `mostrar(titulo, corpo) -> Result<(), ErroNotificacao>` sobre `notify-rust`, com a configuração validada no spike T002 (research R7); sem `unwrap`/`expect`; sem nova tentativa em caso de erro (depende de T002)
- [X] T030 [US3] Acrescentar a `crates/hxcf-aplicativo/src/mensagens.rs` o título e o corpo da notificação, a legenda "Bateria baixa", o texto da opção, a falha ao salvar preferência e as falhas de notificação por plataforma (`#[cfg(target_os)]`), exatamente como em `contracts/ui-bateria.md`; teste: todo texto de falha tem ação (depende de T025)
- [X] T031 [US3] Em `crates/hxcf-aplicativo/src/main.rs`, no `repassar`, alimentar `AvisoBateria` com o `Retrato::bateria` de cada `EventoConexao::Estado` (valor já filtrado, research R9) e, quando `observar` devolver `true`, chamar `notificacao::mostrar` com o nível; erro → registrar uma vez no estado compartilhado (`Estado`) para a janela, sem repetir; ler `data-model.md › Preferencias.aviso_bateria_baixa` de um valor compartilhado que a janela pode alterar (depende de T024, T028, T029, T030)
- [X] T032 [US3] Em `crates/hxcf-aplicativo/src/janela.rs`, acrescentar ao cartão "Bateria" a caixa "Avisar quando a bateria estiver baixa" ligada a `data-model.md › Preferencias.aviso_bateria_baixa`: ao alternar, gravar com `preferencias.rs`; falha → mensagem de `contracts/ui-bateria.md` e a caixa volta ao valor em uso; mostrar a mensagem de falha de notificação vinda de T031 (depende de T026, T031)

**Checkpoint**: as três stories funcionam; quickstart M6–M9 executados

---

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: documentação, auditoria das regras da constituição e validação completa

- [X] T033 [P] Atualizar `README.md`: seção de bateria (o que é mostrado, intervalo de 5 s), aviso de bateria baixa e onde fica `preferencias.conf`, a flag `carga_completa_experimental=sim` marcada como experimental, e os pré-requisitos de notificação (serviço de notificações no Linux, notificações ativadas no Windows)
- [X] T034 [P] Auditoria do Princípio III em `crates/hxcf-nucleo/src/`: a única escrita continua sendo `CONSULTA_STATUS`, no máximo uma por ciclo, nenhuma após falha; nenhum `unwrap`/`expect` fora de testes; bytes e milivolts não aparecem na API pública (comparar com `specs/002-battery-level/contracts/core-api.md`)
- [X] T035 Rodar `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace` em Windows e Linux (CI) e corrigir o que falhar _(Windows e Linux via Docker `rust:latest` / `rustc 1.100.1`: fmt, clippy e 54 testes ok, 6 ignorados.)_
- [ ] T036 Executar o roteiro manual M1–M10 de `specs/002-battery-level/quickstart.md` em Windows e Linux e registrar na descrição do PR os resultados de M3, M4, M6, M7b e M10; atualizar `specs/002-battery-level/research.md` (R3, R4, R7) com o que foi observado, fechando ou reabrindo as **Inferências** _(Windows, PID `0x1723`, 2026-12-09: M1 ok, o cartão mostra 91% (bytes `0F 6D` = 3949 mV) e Conectado em 746 ms. Caixa de aviso grava `sim`/`nao` em `preferencias.conf`, parte de M8. Pendentes: M2–M7b, o reinício de M8, M9 e M10 no Windows; tudo no Linux.)_

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: sem dependências; T002 depende de T001
- **Foundational (Phase 2)**: T003–T009 não dependem da Phase 1; T010 também não. Bloqueia todas as stories
- **US1 (Phase 3)**: depende da Phase 2
- **US2 (Phase 4)**: depende de T013/T014 (filtro e monitor de US1) e de T010
- **US3 (Phase 5)**: depende de T002 (spike), T010 e de `Retrato::bateria` preenchido (T014); a UI usa o cartão de US1/US2
- **Polish (Phase 6)**: depende das stories desejadas

### User Story Dependencies

- **US1 (P1)**: só da Phase 2
- **US2 (P2)**: estende o filtro e o cartão de US1; testável sozinha com `TransporteSimulado`
- **US3 (P3)**: usa `Retrato::bateria` de US1; a máquina de estados é testável sozinha

### Within Each User Story

- Testes escritos primeiro e falhando antes da implementação
- `bateria.rs` é um arquivo só: T004 → T005 → T006 → T011 → T013 → T020 → T022
- `monitor.rs`: T008 → T014 → T023
- `mensagens.rs`: T017 → T025 → T030
- `janela.rs`: T018 → T026 → T032
- `main.rs`: T015 → T024 → T031

### Parallel Opportunities

- Foundational: T003 e T010 em paralelo; T010 em paralelo com toda a cadeia T004–T009
- US1: T012, T016 e T017 em paralelo com T011/T013
- US2: T021 em paralelo com T020
- US3: T027 e T029 em paralelo entre si e com a US2 (arquivos diferentes)
- Polish: T033 e T034 em paralelo

---

## Parallel Example: User Story 1

```text
Task: "T012 Testes de integração em crates/hxcf-nucleo/tests/monitor_bateria.rs"
Task: "T016 Tokens do cartão de bateria em crates/hxcf-aplicativo/src/tema.rs"
Task: "T017 Apresentação da bateria em crates/hxcf-aplicativo/src/mensagens.rs"
```

## Parallel Example: User Story 3

```text
Task: "T027 Testes de AvisoBateria em crates/hxcf-aplicativo/src/aviso_bateria.rs"
Task: "T029 notificacao.rs sobre notify-rust em crates/hxcf-aplicativo/src/notificacao.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Phase 2 (a Phase 1 pode correr em paralelo; só a US3 precisa dela)
2. Phase 3 (US1)
3. **Parar e validar**: M1 e M2 em Windows e Linux; registrar os bytes de T019

### Incremental Delivery

1. Foundational → conversão e protocolo testados
2. US1 → MVP: porcentagem na janela, atualizada a cada 5 s
3. US2 → carregando e flag "Carga completa" (M3–M5 fecham research R3)
4. US3 → aviso nativo com rearme (spike T002 antes)
5. Polish → README, auditoria, roteiro manual completo

---

## Notes

- [P] = arquivos diferentes, sem dependência pendente
- Itens **Inferência** de research.md (R3, R4, R7) são confirmados por T002, T019 e T036; se algum falhar, atualizar research.md antes de mudar o código
- Nenhuma tarefa envia comando de alteração ao headset (FR-007, Princípio III)
- FR-002 diz "no máximo a cada 5 segundos": o app usa 5 s (T015); se a verificação de hardware da 001 exigir 4 s, o mesmo `intervalo_consulta_periodica` atende às duas features
- Commit após cada tarefa ou grupo lógico, pela skill `git-commit`
