# Implementation Plan: Modo do LED

**Branch**: `004-led-mode` | **Date**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

**Status**: Cancelada — ver [research.md](./research.md) R4.

**Input**: Feature specification from `specs/004-led-mode/spec.md`

## Summary

A pesquisa da Fase 0 e as verificações em hardware real (Windows 11, VID `0x0951`, PID `0x1723`, em
2026-12-10) confirmaram que o HyperX Cloud Flight não envia relatório espontâneo ao trocar o modo
do LED pelo botão físico, não inclui o modo na resposta de status (`21 FF 05`) e não possui
comando de escrita de LED documentado em fontes públicas ou reproduzível. Conforme previsto nas
*Assumptions* da especificação e nos requisitos FR-002 e FR-005, a feature `004-led-mode` está
**cancelada**, sem código de produção nem cartão de LED a implementar.

## Technical Context

**Language/Version**: N/A (feature cancelada; nenhuma alteração de código)

**Primary Dependencies**: N/A (nenhuma dependência adicionada)

**Storage**: N/A

**Testing**: N/A (nenhum teste novo; utilizadas apenas as sondas `#[ignore]` já existentes em
`crates/hxcf-nucleo/tests/hardware.rs` durante a Fase 0)

**Target Platform**: N/A (Windows e Linux permanecem sem suporte a controle/leitura de LED)

**Project Type**: N/A

**Performance Goals**: N/A

**Constraints**: N/A (Princípio III preservado: nenhuma escrita HID não documentada é enviada)

**Scale/Scope**: N/A (nenhum módulo de código criado ou alterado)

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Princípio / Regra | Avaliação | Status |
|---|---|---|
| I. Rust multiplataforma | N/A — nenhuma mudança de código em Windows ou Linux | ✅ |
| II. Núcleo isolado | N/A — nenhum módulo ou tipo adicionado a `hxcf-nucleo` ou `hxcf-aplicativo` | ✅ |
| III. Segurança do dispositivo | Cumprido integralmente: sem comando documentado e verificado, nenhuma escrita é enviada e a feature foi cancelada em vez de arriscar pacotes não verificados | ✅ |
| IV. Testável sem hardware | Os testes de hardware utilizados na investigação (`observa_eventos_de_energia_por_2_minutos` e `sonda_colecao_ff90_do_receptor_novo`) já existiam marcados com `#[ignore]`; `cargo test` segue passando sem hardware | ✅ |
| V. Escopo enxuto | Nenhuma dependência, abstração ou UI especulativa adicionada | ✅ |
| VI. Português + RFC 430 | N/A — nenhum identificador novo em código; documentação da decisão em português | ✅ |
| VII. Design system | `DESIGN.md` atualizado (com justificativa em `research.md`) para remover o cartão de LED (§6.1, §6.2, §6.5, §6.8 e §9) | ✅ |
| Restrições técnicas e processo | Sem alterações de protocolo; sem privilégios elevados; sem telemetria | ✅ |

**Re-check pós-decisão**: todas as diretrizes da constituição estão atendidas ✅. Nenhuma violação
a justificar.

## Project Structure

### Documentation (this feature)

```text
specs/004-led-mode/
├── spec.md              # Especificação clarificada e marcada como Cancelada (2026-12-10)
├── plan.md              # Este arquivo (Status: Cancelada)
└── research.md          # Evidências das fontes e capturas em hardware (R1–R4)
```

*Nota*: como a feature foi cancelada na Fase 0, os artefatos de Fase 1 e Fase 2 (`data-model.md`,
`contracts/`, `quickstart.md` e `tasks.md`) não foram gerados.

### Source Code (repository root)

Nenhuma mudança no código-fonte (`crates/hxcf-nucleo` e `crates/hxcf-aplicativo` intactos). Apenas
documentação do repositório atualizada (`AGENTS.md`, `DESIGN.md`, `README.md` e `specs/004-led-mode/`).

## Complexity Tracking

Nenhuma violação da constituição; nada a justificar.
