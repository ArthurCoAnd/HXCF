# Quickstart / Validação: Nível de Bateria

**Feature**: `002-battery-level`. Contratos: [core-api](./contracts/core-api.md),
[ui-bateria](./contracts/ui-bateria.md). Regras e vetores: [data-model](./data-model.md),
[research](./research.md).

## Pré-requisitos

- Os mesmos da [001](../001-device-connection/quickstart.md#pré-requisitos).
- **Linux**: um serviço de notificações ativo (GNOME e KDE já têm).
- **Windows**: notificações ativadas em Configurações → Sistema → Notificações.
- Para os testes manuais: headset HyperX Cloud Flight, cabo de carga e um relógio.

## 1. Validação sem hardware (CI, ambos os SOs)

```powershell
cargo fmt --all --check
```

```powershell
cargo clippy --workspace --all-targets -- -D warnings
```

```powershell
cargo test --workspace
```

Esperado: tudo passa sem headset. Os testes cobrem:

- Conversão mV → % com os vetores de research R2 (inclusive 3648/3649, 3975/3976 e
  4107/4108).
- Interpretação dos bytes 3–4: `0x0E`/`0x0F` → nível; `0x10` com `b[4] ≥ 12` → carregando;
  `0x10` com `b[4] ≤ 11` → `Completo` com a flag, senão 100% `Descarregando`; `0x00`, `0x0D`,
  `0x11`, `0xFF` → descartada.
- Filtro FR-008 com os vetores do data-model.
- Monitor com `TransporteSimulado`:
  - a primeira resposta já traz `bateria`;
  - com `Some(5 s)`, exatamente uma consulta por ciclo em `Conectado` e nenhuma reenviada após
    falha;
  - `bateria = None` em `HeadsetDesligado`, `NaoEncontrado`, `SemPermissao` e `Ocupado`;
  - leitura fora da faixa mantém o valor e o estado `Conectado`;
  - resposta recebida pelo `ler_eventos` também atualiza `bateria`.
- `AvisoBateria` com os vetores do data-model (oscilação 15 ↔ 16 → um aviso só; carga com o
  headset desligado rearma via ≥ 20%; recuperação para 17% não rearma).
- `preferencias.conf`: arquivo ausente, linha inválida e valor desconhecido → padrões;
  gravação e releitura num diretório temporário.
- Todo texto de bateria e de falha tem ação (FR-007 da 001).

## 2. Testes com hardware (`#[ignore]`)

```powershell
cargo test --workspace -- --ignored --test-threads=1
```

Esperado com o headset ligado: a resposta de status traz `b[3] ∈ {0x0E, 0x0F, 0x10}` e a
conversão dá um valor entre 0 e 100. Registrar no PR o SO, o PID, os bytes 3–4 e o % exibido.

## 3. Roteiro manual (Windows e Linux)

| # | Passo | Esperado | Requisito |
|---|---|---|---|
| M1 | Headset ligado; abrir o app | Porcentagem no cartão Bateria em ≤ 3 s | SC-001, US1-1 |
| M2 | Desligar o headset | "—" no cartão em ≤ 2 s; nenhum valor antigo | FR-006, US1-2 |
| M3 | Conectar o cabo de carga; cronometrar | "Carregando" em ≤ 10 s; 10 repetições, todas dentro do limite | SC-003, US2-1 |
| M4 | Carregar até o fim, **tirar o cabo**; cronometrar | "Carregando" some em ≤ 10 s e aparece ≥ 95%. Registrar os bytes 3–4 perto do fim da carga (com o cabo) e quanto tempo a tensão fica acima de 4107 mV sem o cabo | US2 (teste independente), SC-002(b), research R3 |
| M5 | Com `carga_completa_experimental=sim`, repetir a carga até o fim | "Carga completa" com o cabo ligado; registrar os bytes | US2-2, FR-003 |
| M6 | Descarga completa com o app aberto, anotando o % a cada 15 min | O valor nunca sobe; aparece **um** aviso nativo em ≤ 15%; o headset não desliga antes de o valor chegar a ≤ 15%. Registrar a última leitura, se apareceu `b[3] < 0x0E` e quantas vezes o cartão piscou "—" (resposta perdida) | SC-002(a)(c), SC-004, research R4 |
| M7 | Abrir o app com a bateria ≤ 15% | Um aviso, uma vez | US3-3 |
| M7b | Depois de um aviso, desligar o headset, carregá-lo desligado até o fim, religar e descarregar de novo até 15% | Um novo aviso nessa segunda descarga | FR-004, SC-004 |
| M8 | Desmarcar "Avisar quando a bateria estiver baixa"; reiniciar o app com ≤ 15% | Nenhum aviso; a caixa continua desmarcada após reiniciar | FR-005 |
| M9 | Janela escondida na bandeja durante M6 | O aviso aparece mesmo assim | US3 |
| M10 | Windows: observar o remetente da notificação | Registrar o nome exibido (research R7) | — |

Registrar no PR os resultados de M3, M4, M6 e M10, que fecham as **Inferências** de research
R3, R4 e R7.
