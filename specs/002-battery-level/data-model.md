# Modelo de Dados: Nível de Bateria

**Feature**: `002-battery-level` | Fonte: [spec.md](./spec.md), [research.md](./research.md).
Estende o [modelo da 001](../001-device-connection/data-model.md).

Os tipos de bateria vivem em `hxcf-nucleo` e não são persistidos. A preferência do aviso e a
flag experimental pertencem ao `hxcf-aplicativo` (fim deste documento).

## Nível de bateria (`NivelBateria`)

| Campo | Tipo | Regra |
|---|---|---|
| `valor` | `u8` (privado) | 0–100 (FR-001); construído só por `NivelBateria::novo(u8) -> Option<NivelBateria>` (> 100 → `None`); lido por `valor(&self) -> u8` |

## Estado de carga (`EstadoCarga`)

| Variante | Quando (research R3) |
|---|---|
| `Descarregando` | `b[3] ∈ {0x0E, 0x0F}`; ou `b[3] = 0x10` e mV ≤ 4107 com a flag experimental desligada (nível 100%) |
| `Carregando` | `b[3] = 0x10` e mV > 4107 |
| `Completo` | `b[3] = 0x10` e mV ≤ 4107 **e** `carga_completa_experimental = true` |

## Bateria (`Bateria`)

O que a UI recebe, dentro do `Retrato`.

| Campo | Tipo | Regra |
|---|---|---|
| `nivel` | `Option<NivelBateria>` | Valor **filtrado** (FR-008). `None` em `Carregando` (o headset não informa %) e antes da primeira leitura válida |
| `carga` | `EstadoCarga` | Da última leitura válida |

Combinações possíveis:

| `carga` | `nivel` |
|---|---|
| `Descarregando` | `Some(n)` |
| `Carregando` | `None` |
| `Completo` | `Some(100)` |

## Retrato (alteração)

| Campo | Tipo | Regra |
|---|---|---|
| `estado` | `EstadoConexao` | Igual à 001 |
| `receptores_extras` | `usize` | Igual à 001 |
| `bateria` | `Option<Bateria>` | **Novo.** `Some` só quando `estado` é `Conectado` e já houve uma leitura válida; `None` em qualquer outro estado (FR-006), por construção |

O monitor emite um novo `Retrato` quando `bateria` muda, como já faz com o estado.

## Leitura de status (`LeituraStatus`, interna ao núcleo)

Resultado de `protocolo::interpretar` para uma resposta de 15/20 bytes. Não sai do núcleo.

| Variante | Origem |
|---|---|
| `Nivel(u8)` | `b[3] ∈ {0x0E, 0x0F}`: % pela curva (research R2) |
| `Carregando` | `b[3] = 0x10`, mV > 4107 |
| `CheioSemCarregar` | `b[3] = 0x10`, mV ≤ 4107 (candidato a "Carga completa") |
| `ForaDaFaixa` | qualquer outro `b[3]` (research R4) |

`Relatorio::RespostaStatus` passa a carregar a `LeituraStatus`. Qualquer resposta válida em
tamanho continua contando como "headset respondeu" para o estado de conexão da 001, inclusive
`ForaDaFaixa`.

## Filtro de exibição (`FiltroExibicao`, interno ao núcleo) — FR-008

| Campo | Tipo |
|---|---|
| `exibido` | `Option<Bateria>` |
| `abaixo_seguidas` | `u8` (0, 1) |

Regras, para cada `LeituraStatus`:

| Leitura | Efeito |
|---|---|
| `ForaDaFaixa` | ignorada; nada muda |
| `Carregando` | `exibido = { carga: Carregando, nivel: None }`; zera a contagem |
| `CheioSemCarregar` | com flag: `{ Completo, Some(100) }`, zera a contagem; sem flag: tratada como `Nivel(100)` |
| `Nivel(n)` com `exibido` `None` ou carga ≠ `Descarregando` | mostra `n` direto (primeira leitura, ou a carga acabou) |
| `Nivel(n)`, `n ≥` exibido | nada muda; zera a contagem (FR-008: nunca sobe) |
| `Nivel(n)`, `n <` exibido, 1ª vez | contagem = 1; nada muda |
| `Nivel(n)`, `n <` exibido, 2ª seguida | exibe `n`; contagem = 0 |

O filtro é criado ao entrar em `Conectado` e descartado ao sair. Por isso a regra "nunca sobe"
vale só dentro de uma mesma conexão: depois de reconectar ou de uma resposta perdida, a
primeira leitura é exibida direto, mesmo que seja maior (clarificação, FR-008).

Vetores de teste (exibido inicialmente 42%, descarregando):

| Leituras | Exibido depois |
|---|---|
| 41 | 42 |
| 41, 41 | 41 |
| 41, 42, 41 | 42 |
| 41, ForaDaFaixa, 40 | 40 |
| 43 | 42 |
| Carregando, 60 | 60 |

## Constantes novas (`constantes.rs`, com fonte)

| Nome | Valor | Fonte |
|---|---|---|
| `LIMITE_CARREGANDO_MV` | 4107 (`0x100B`) | S3 |
| `LIMITE_CHEIO_MV` | 3975 | S3 |
| `LIMITE_LINEAR_MV` | 3648 | S3 |
| `COEFICIENTES_CURVA` | `[5452299.0, -5706.256, 2.238321, -3.900299e-4, 2.547505e-8]` (v⁰…v⁴, `f64`) | S3 |
| `FATOR_LINEAR` | 0.00125 | S3 |
| `BYTE_ALTO_VALIDOS` | `[0x0E, 0x0F, 0x10]` | S1 |
| `BYTE_ALTO_CARGA` | `0x10` | S1, S3 |

## ConfigMonitor (alteração)

| Campo | Padrão | Uso |
|---|---|---|
| `intervalo_consulta_periodica` | `None` (o app passa `Some(5 s)`, research R5) | Igual à 001 |
| `carga_completa_experimental` | `false` | **Novo.** Liga `EstadoCarga::Completo` (FR-003) |

## No aplicativo

### Preferências (`Preferencias`) — research R8

| Chave | Tipo | Padrão |
|---|---|---|
| `aviso_bateria_baixa` | `bool` (`sim`/`nao`) | `true` |
| `carga_completa_experimental` | `bool` (`sim`/`nao`) | `false` |

Lidas uma vez ao iniciar. A flag experimental vale a partir do próximo início do app, porque é
passada ao `ConfigMonitor`. Falhas de leitura usam o padrão; falha ao gravar gera um
`ErroPreferencias` tipado e uma mensagem acionável.

### Aviso de bateria baixa (`AvisoBateria`) — FR-004, research R9

| Estado | Entrada | Próximo | Ação |
|---|---|---|---|
| `Armado` | `Descarregando`, nível ≤ 15 | `Disparado` | notifica, se `aviso_bateria_baixa` |
| `Armado` | outra | `Armado` | — |
| `Disparado` | `Carregando` ou `Completo` | `Armado` | — |
| `Disparado` | `Descarregando`, nível ≥ 20 (`LIMITE_REARME`) | `Armado` | — |
| `Disparado` | `Descarregando`, nível < 20, ou `None` | `Disparado` | — |

Constantes do app: `LIMITE_AVISO = 15`, `LIMITE_REARME = 20`.

Estado inicial: `Armado`. Não é persistido.

Vetores de teste:

| Sequência | Avisos |
|---|---|
| 16, 15, 14 | 1 |
| 16, 15, 16, 15 | 1 |
| abrir com 12 | 1 |
| 15, None, 15 | 1 |
| 15, Carregando, 15 | 2 |
| 15, None, 90 (carregado desligado), 15 | 2 |
| 15, None, 17 (recuperação em repouso), 15 | 1 |
| 15 com a preferência desligada | 0 |
