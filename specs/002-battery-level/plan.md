# Implementation Plan: Nível de Bateria

**Branch**: `002-battery-level` | **Date**: 2026-12-09 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/002-battery-level/spec.md`

## Summary

Mostrar a porcentagem de bateria do HyperX Cloud Flight, o estado de carga e um aviso nativo
de bateria baixa (15%, uma vez por descarga). Abordagem: reaproveitar a consulta de status da
feature 001 (`21 FF 05`), agora enviada a cada 5 s enquanto `Conectado`. A resposta é
interpretada como tensão em milivolts (bytes 3–4) e convertida em porcentagem pela curva da S3,
calculada em `f64` (research R1–R3). O núcleo entrega `Bateria` dentro do `Retrato` (sempre
`None` fora de `Conectado`). O filtro anti-oscilação da FR-008 (só desce, e só depois de 2
leituras seguidas) também roda no núcleo. No app, a lógica do aviso roda na thread que repassa
eventos, para funcionar com a janela escondida, e a notificação usa `notify-rust`. O cartão de
bateria segue o DESIGN.md §6.3. A preferência do aviso e a flag experimental de "Carga
completa" ficam em um arquivo `chave=valor` no diretório de configuração do usuário.

## Technical Context

**Language/Version**: Rust `stable` (edição 2024), workspace existente

**Primary Dependencies**: as da 001 (`hidapi`, `thiserror`, `eframe`, `tray-icon`, `gtk`,
`winreg`), mais **`notify-rust` 4.x** no app, para a notificação nativa (research R7). Nenhuma
dependência nova no núcleo.

**Storage**: arquivo `preferencias.conf` (`chave=valor`, UTF-8) em
`%APPDATA%\HXCF\` (Windows) ou `$XDG_CONFIG_HOME/hxcf/` (padrão `~/.config/hxcf/`) no Linux.
Chaves: `aviso_bateria_baixa` e `carga_completa_experimental` (research R8).

**Testing**: `cargo test` com `TransporteSimulado` e vetores de bytes fixos (curva, faixas,
carga, filtro, aviso); testes de hardware `#[ignore]`; roteiro manual em
[quickstart.md](./quickstart.md)

**Target Platform**: Windows 10/11 e Linux desktop (x86_64), usuário sem privilégios

**Project Type**: aplicativo desktop (bandeja + janela) sobre crate de biblioteca

**Performance Goals**: bateria visível em ≤ 3 s ao abrir (SC-001: a consulta inicial da 001 já
traz a leitura, em ≤ 2 s); "Carregando" em ≤ 10 s (SC-003: ciclo de 5 s + 1 s de espera = 6 s
no pior caso)

**Constraints**: única escrita é `CONSULTA_STATUS` (FR-007), uma por ciclo, nunca repetida
após falha; sem admin/root; sem rede (D-Bus e WinRT são IPC local); nenhum `unwrap`/`expect`
em I/O

**Scale/Scope**: 1 headset; 1 leitura a cada 5 s; 4 módulos novos (núcleo: `bateria`; app:
`aviso_bateria`, `preferencias`, `notificacao`) e mudanças em módulos existentes

Nenhum item ficou como NEEDS CLARIFICATION. O que está marcado como **Inferência** em
[research.md](./research.md) são verificações de hardware, não lacunas de design.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Princípio / Regra | Avaliação | Status |
|---|---|---|
| I. Rust multiplataforma | Mesmo comportamento em Windows e Linux. O código de plataforma (caminho do arquivo de preferências) fica atrás de `#[cfg(target_os)]` em `preferencias.rs`; a notificação fica isolada em `notificacao.rs` (o `notify-rust` cobre os dois sistemas) | ✅ |
| II. Núcleo isolado | Conversão de bytes e filtro FR-008 no `hxcf-nucleo`; a UI recebe `Bateria`/`NivelBateria`/`EstadoCarga` (tipos de domínio), nunca milivolts nem bytes; erros tipados | ✅ |
| III. Segurança do dispositivo | Nenhuma escrita nova: só `CONSULTA_STATUS` (S1, S2, S3), uma a cada 5 s em `Conectado`, sem reenvio após falha. "Carga completa" sem fonte confirmada fica atrás de `carga_completa_experimental`, desligada por padrão (FR-003) | ✅ |
| IV. Testável sem hardware | Curva, faixas, carga e filtro testados com vetores fixos (research R2, R4); monitor com `TransporteSimulado` programado com respostas de bateria; aviso e preferências como lógica pura/diretório temporário | ✅ |
| V. Escopo enxuto | Só o que a spec pede. Uma dependência nova (`notify-rust`, justificada em R7); preferências sem `serde`/`toml` (R8); bateria na bandeja adiada (clarificação) | ✅ |
| VI. Português + RFC 430 | Identificadores novos em português sem acento (`NivelBateria`, `EstadoCarga::Carregando`, `aviso_bateria_baixa`) | ✅ |
| VII. Design system | Cartão de bateria conforme DESIGN.md §6.3 (anel, `TEXTO_DESTAQUE`, cores ≤ 15% / ≤ 5%, "—" sem leitura) e §6.8 (notificação nativa), com tokens de `tema.rs` | ✅ |
| Restrições: constantes centralizadas com fonte; sem telemetria | Limites de tensão e coeficientes em `constantes.rs`, com a fonte (S1/S3) por valor; nenhum acesso à rede | ✅ |
| Mensagens acionáveis | Falha de notificação e de gravação de preferência têm texto com ação ([contracts/ui-bateria.md](./contracts/ui-bateria.md)) | ✅ |

**Nota (licença da S3)**: a curva vem do HeadsetControl, que é GPL-3.0. O HXCF reimplementa a
fórmula (coeficientes de um ajuste numérico) com atribuição, sem copiar código. Como este
repositório ainda não tem licença, a decisão fica com o mantenedor. A alternativa já
documentada é a tabela da S1, sob licença MIT (research R1).

**Spec alinhada**: tudo abaixo já está refletido na spec e nos artefatos.

- FR-002 passou a dizer "no máximo a cada 5 segundos", com um único ciclo de consulta
  compartilhado com a 001: se a verificação de hardware da 001 exigir 4 s, o mesmo timer
  atende às duas features (research R5). Aplicado na análise de 2026-12-09.

Resolvido na segunda rodada de clarificação (2026-12-09):

- FR-003: "Carregando" só com tensão > 4107 mV (S3); `0x10` com byte 4 ≤ 11 é 100% sem
  rótulo, e "Carga completa" fica atrás da flag (research R3).
- FR-008 e SC-002(a) valem dentro de uma mesma conexão (research R6).
- FR-004: o aviso também rearma quando o valor exibido chega a 20% ou mais, o que cobre a carga
  feita com o headset desligado (research R9).

**Re-check pós-design (Fase 1)**: data-model, contratos e quickstart mantêm todas as linhas
acima ✅. Nenhuma violação; Complexity Tracking vazio.

## Project Structure

### Documentation (this feature)

```text
specs/002-battery-level/
├── plan.md              # Este arquivo
├── research.md          # Fase 0
├── data-model.md        # Fase 1
├── quickstart.md        # Fase 1
├── contracts/
│   ├── core-api.md      # Acréscimos à API pública de hxcf-nucleo
│   └── ui-bateria.md    # Cartão, textos, aviso e preferências
└── tasks.md             # Fase 2 (/speckit-tasks — ainda não criado)
```

### Source Code (repository root)

```text
crates/
├── hxcf-nucleo/
│   ├── src/
│   │   ├── lib.rs               # MOD: reexporta Bateria, NivelBateria, EstadoCarga
│   │   ├── constantes.rs        # MOD: limites de tensão (mV), coeficientes da curva, faixa válida — com fonte
│   │   ├── bateria.rs           # NOVO: tipos de domínio, conversão mV → %, FiltroExibicao (FR-008)
│   │   ├── protocolo.rs         # MOD: Relatorio::RespostaStatus(LeituraStatus); interpretar bytes 3–4
│   │   ├── estado.rs            # MOD: Retrato ganha `bateria: Option<Bateria>`
│   │   ├── monitor.rs           # MOD: consultar() devolve a leitura; tratamento único da resposta; filtro; ConfigMonitor.carga_completa_experimental
│   │   └── transporte/simulado.rs # MOD: resposta de status programável (bytes 3–4)
│   └── tests/
│       ├── comum/mod.rs         # MOD: helpers de resposta de bateria
│       ├── monitor_*.rs         # MOD: Retrato com o campo `bateria`
│       ├── monitor_bateria.rs   # NOVO: leitura, carga, filtro, None fora de Conectado, ciclo de 5 s
│       ├── monitor_bateria_carga.rs # NOVO: carregando, cheio sem carregar com e sem a flag
│       └── hardware.rs          # MOD: leitura real de bateria (#[ignore])
└── hxcf-aplicativo/
    ├── Cargo.toml               # MOD: + notify-rust
    └── src/
        ├── main.rs              # MOD: ConfigMonitor com 5 s + flag; aviso no repassar()
        ├── preferencias.rs      # NOVO: preferencias.conf (cfg windows/linux para o caminho)
        ├── aviso_bateria.rs     # NOVO: máquina de estados do aviso (FR-004), lógica pura
        ├── notificacao.rs       # NOVO: notify-rust; falha → aviso interno, sem repetir
        ├── janela.rs            # MOD: cartão de bateria (DESIGN §6.3) + opção do aviso
        ├── mensagens.rs         # MOD: textos de bateria
        └── tema.rs              # MOD: tokens que faltarem (anel, TEXTO_DESTAQUE, VERMELHO_A400)
specs/001-device-connection/contracts/core-api.md  # MOD: aponta para os acréscimos da 002
README.md                        # MOD: bateria, aviso, preferencias.conf, flag experimental
.github/workflows/ci.yml         # MOD, se o notify-rust exigir pacotes apt novos
```

**Structure Decision**: mesmo workspace de duas crates da 001. A conversão e o filtro ficam no
núcleo (domínio, testáveis sem UI). Aviso, preferências e notificação ficam no app, porque são
preocupações do aplicativo e do SO (Princípio II). Nenhuma crate nova.

## Complexity Tracking

Nenhuma violação da constituição; nada a justificar.
