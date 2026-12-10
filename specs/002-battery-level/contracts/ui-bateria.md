# Contrato: bateria na interface (janela, aviso e preferências)

**Feature**: `002-battery-level`. Textos em pt-BR, em `mensagens.rs`; visual conforme
DESIGN.md §6.3 e §6.8; tokens de `tema.rs`.

## Cartão "Bateria"

Fica logo abaixo do cartão "Conexão" e é sempre exibido.

| `Retrato` | Centro do anel | Anel | Linha abaixo |
|---|---|---|---|
| `bateria = None` (qualquer estado) | "—" | só a trilha | — (o cartão Conexão explica o motivo) |
| `Descarregando`, `n > 15` | "`n`%" | preenchido `n`%, `COR_PRIMARIA_FORTE` | — |
| `Descarregando`, `5 < n ≤ 15` | "`n`%" em `COR_AVISO` | `COR_AVISO` | "Bateria baixa" |
| `Descarregando`, `n ≤ 5` | "`n`%" em `VERMELHO_A400` | `VERMELHO_A400` | "Bateria baixa" |
| `Carregando` | "—" | só a trilha | ícone de raio + "Carregando" |
| `Completo` (só com a flag) | "100%" | cheio | "Carga completa" |

- A porcentagem usa `TEXTO_DESTAQUE` com algarismos tabulares.
- Valor antigo nunca aparece depois que `bateria` vira `None`.

## Opção do aviso (FR-005)

- Caixa no cartão "Bateria": "Avisar quando a bateria estiver baixa", marcada por padrão e
  refletindo `aviso_bateria_baixa`.
- Falha ao gravar: "Não foi possível salvar a preferência. Verifique se a pasta de
  configuração do usuário (`%APPDATA%\HXCF` ou `~/.config/hxcf`) pode ser gravada." A caixa
  volta ao valor em uso.

## Notificação de bateria baixa (FR-004)

- Título: "Bateria do headset baixa"
- Corpo: "O HyperX Cloud Flight está com `n`% de bateria. Conecte o cabo de carga."
- Disparo e rearme: [data-model, Aviso de bateria baixa](../data-model.md#aviso-de-bateria-baixa-avisobateria--fr-004-research-r9).
- Falha ao mostrar: não repete. No cartão, uma vez por falha:
  - Linux: "Não foi possível mostrar a notificação de bateria baixa. Verifique se o ambiente
    gráfico tem um serviço de notificações ativo."
  - Windows: "Não foi possível mostrar a notificação de bateria baixa. Verifique se as
    notificações estão ativadas nas Configurações do Windows."

## Flag experimental "Carga completa"

- Sem controle na UI nesta feature. Ativada com `carga_completa_experimental=sim` em
  `preferencias.conf`, documentada no README como experimental. Vale a partir do próximo
  início do app.
