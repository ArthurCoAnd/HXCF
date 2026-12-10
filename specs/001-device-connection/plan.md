# Implementation Plan: Detecção e Conexão do Headset

**Branch**: `001-device-connection` | **Date**: 2026-12-09 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/001-device-connection/spec.md`

## Summary

Detectar o receptor USB do HyperX Cloud Flight (VID `0x0951`, PID `0x16C4`/`0x1723`) em Windows
e Linux, distinguir cinco estados de conexão (Conectado, Headset desligado, Não encontrado, Sem
permissão, Ocupado) e atualizá-los em tempo real. Abordagem: workspace Rust com a crate de
biblioteca `hxcf-nucleo` (transporte HID abstraído por trait, monitor em thread com polling de
1 s, uma consulta de status documentada para saber se o headset está ligado, eventos `64 01/03`
depois disso; consulta a cada 4 s enquanto conectado só se o hardware não avisar a perda de
alcance) e a crate `hxcf-aplicativo`, um aplicativo residente de bandeja + janela
(`tray-icon` + `eframe`) com a opção "Iniciar com o sistema", desligada por padrão (FR-009).
Com mais de um receptor, mantém o que está em uso e, ao iniciar, prefere aquele cujo headset
responde. Detalhes em [research.md](./research.md).

## Technical Context

**Language/Version**: Rust `stable` (edição 2024)

**Primary Dependencies**: `hidapi` 2.6 (`linux-static-hidraw`, `windows-native`), `thiserror`
(núcleo); `eframe`/`egui`, `tray-icon` (+ `gtk` no Linux) e `winreg` (só Windows) no app.
Justificativas em research R7, R11, R12, R15.

**Storage**: somente a opção "Iniciar com o sistema", guardada na própria entrada de início
automático do SO, que é a fonte de verdade: valor `HXCF` em
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run` (Windows) ou
`$XDG_CONFIG_HOME/autostart/hxcf.desktop` (Linux). Sem arquivo de configuração próprio
(research R15).

**Testing**: `cargo test` com `TransporteSimulado` (sem hardware); testes de hardware `#[ignore]`;
roteiro manual em [quickstart.md](./quickstart.md)

**Target Platform**: Windows 10/11 e Linux desktop (x86_64), usuário sem privilégios

**Project Type**: aplicativo desktop (bandeja + janela) sobre crate de biblioteca

**Performance Goals**: estado inicial em ≤ 2 s (SC-001); mudanças em ≤ 5 s (SC-002) — projeto
garante ≤ 2 s para receptor e liga/desliga (polling 1 s + timeout de consulta 1 s) e ≤ 5 s para
perda de alcance com a consulta periódica (4 s + 1 s), se ela for necessária

**Constraints**: detecção somente leitura (FR-008); sem admin/root; sem rede; nenhum
`unwrap`/`expect` em I/O; escrita nunca repetida em loop

**Scale/Scope**: 1 usuário, 1 receptor ativo (extras apenas informados, escolha em research
R14); 2 crates

Nenhum item ficou como NEEDS CLARIFICATION: a forma da interface foi decidida pelo usuário
(research R1); os itens marcados como **Inferência** em research.md são verificações de
hardware, não lacunas de design.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Princípio / Regra | Avaliação | Status |
|---|---|---|
| I. Rust multiplataforma | Só Rust; mesmo comportamento em Windows/Linux; código de plataforma (checagem de permissão Linux, mapeamento de erro Windows, loop GTK, entrada de início automático) atrás de `#[cfg(target_os)]` no transporte/app, fora do domínio | ✅ |
| I. Build sem warnings no CI | CI com matriz Windows + Linux rodando fmt/clippy `-D warnings`/test | ✅ |
| II. Núcleo isolado | `hxcf-nucleo` sem dependência de UI; app usa só a API em [contracts/core-api.md](./contracts/core-api.md); tipos de domínio (`EstadoConexao`, `Modelo`); `Result` com `ErroDispositivo` tipado | ✅ |
| III. Segurança do dispositivo | Única escrita: `CONSULTA_STATUS` (`21 FF 05` + zeros), formato documentado em S1/S2/S3, é consulta de status e não altera configuração. Uma por abertura de receptor (inclusive candidatos na escolha de R14) ou evento `64 01`; a cada 4 s enquanto `Conectado` só se o hardware exigir (exceção de FR-008); nunca reenviada após falha. Nenhum comando de alteração (FR-008) | ✅ (ver nota) |
| IV. Testável sem hardware | Traits `Transporte`/`Canal` com mock; vetores de bytes fixos para relatórios válidos, curtos e inválidos; testes de hardware `#[ignore]` | ✅ |
| V. Escopo enxuto | Detecção/estado e "Iniciar com o sistema", que está na spec (FR-009) e é necessário para 002/005. Dependências justificadas (`winreg` em R15); sem hotplug por plataforma (polling); sem async runtime; uma única interface | ✅ |
| Restrições: hidapi, udev, sem admin no Windows, constantes centralizadas com fonte, sem telemetria | `hidapi`; `empacotamento/linux/70-hxcf.rules` com `uaccess`; `windows-native` sem drivers; `hxcf-nucleo/src/constantes.rs` com VID/PID/usage pages/relatórios e URL da fonte por valor; nenhuma dependência de rede | ✅ |
| Mensagens acionáveis | [contracts/ui-mensagens.md](./contracts/ui-mensagens.md) dá ação para todo estado/erro | ✅ |

**Nota (Princípio III vs. FR-008)**: no nível de transporte, a consulta de status é um relatório
de saída HID. Ela é tratada como **leitura** porque (a) apenas solicita o status, (b) o formato
é documentado em três implementações independentes, (c) não muda nenhuma configuração do
headset, (d) nunca é reenviada após falha. Sem ela, SC-001 e US1-cenário-2 não são atingíveis.
A consulta periódica de 4 s não é um "loop de escrita" no sentido do Princípio III: não é
reenvio de uma escrita que falhou, é permitida explicitamente por FR-008 e só é ativada se o
hardware não avisar a perda de alcance. A clarificação de 2026-12-09 confirmou essa leitura. Se a
verificação em hardware mostrar efeito colateral, o fallback é o modo passivo (research R5).

**Spec alinhada**: a clarificação de 2026-12-09 corrigiu FR-002 para 5 estados (incluindo
`Ocupado`), em linha com o modelo de dados.

**Re-check pós-design (Fase 1)**: data-model, contratos e quickstart mantêm todas as linhas
acima ✅. Nenhuma violação; Complexity Tracking vazio.

## Project Structure

### Documentation (this feature)

```text
specs/001-device-connection/
├── plan.md              # Este arquivo
├── research.md          # Fase 0
├── data-model.md        # Fase 1
├── quickstart.md        # Fase 1
├── contracts/
│   ├── core-api.md      # API pública de hxcf-nucleo
│   └── ui-mensagens.md  # Estados → texto/ação na UI
└── tasks.md             # Fase 2 (/speckit-tasks — ainda não criado)
```

### Source Code (repository root)

```text
Cargo.toml                       # workspace
crates/
├── hxcf-nucleo/
│   ├── Cargo.toml
│   ├── src/
│   │   ├── lib.rs               # reexporta a API pública
│   │   ├── constantes.rs        # VID/PID, usage pages, relatórios — com fonte (S1–S3)
│   │   ├── modelo.rs            # Modelo, Dispositivo, DispositivoId
│   │   ├── estado.rs            # EstadoConexao, Retrato, EventoConexao
│   │   ├── erro.rs              # ErroDispositivo
│   │   ├── protocolo.rs         # CONSULTA_STATUS, interpretar(&[u8])
│   │   ├── transporte/
│   │   │   ├── mod.rs           # traits Transporte, Canal; EntradaHid
│   │   │   ├── hidapi.rs        # TransporteHidapi (+ cfg linux: checagem de permissão; cfg windows: ocupado)
│   │   │   └── simulado.rs      # TransporteSimulado (cfg(test) / feature "simulado")
│   │   └── monitor.rs           # thread, polling, escolha do receptor (R14), máquina de estados
│   └── tests/
│       ├── monitor_transicoes.rs   # com TransporteSimulado
│       └── hardware.rs             # #[ignore]
└── hxcf-aplicativo/
    ├── Cargo.toml
    └── src/
        ├── main.rs              # inicia Monitor, bandeja e janela; argumento --bandeja
        ├── bandeja.rs           # tray-icon; cfg linux: thread GTK
        ├── janela.rs            # eframe: tela de status + opção "Iniciar com o sistema"
        ├── inicio_automatico.rs # cfg windows: chave Run (winreg); cfg linux: .desktop XDG (R15)
        └── mensagens.rs         # textos pt-BR (contracts/ui-mensagens.md)
empacotamento/
└── linux/
    └── 70-hxcf.rules            # regra udev (research R9)
.github/workflows/ci.yml         # matriz windows-latest + ubuntu-latest: fmt, clippy, test
```

**Structure Decision**: workspace Cargo com duas crates — `hxcf-nucleo` (biblioteca, Princípio II)
e `hxcf-aplicativo` (binário de bandeja + janela). As features 002–005 acrescentam módulos a essas
mesmas crates; nenhuma crate nova é prevista.

## Complexity Tracking

Nenhuma violação da constituição; nada a justificar.
