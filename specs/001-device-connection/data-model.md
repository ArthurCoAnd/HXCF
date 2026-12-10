# Modelo de Dados: Detecção e Conexão do Headset

**Feature**: `001-device-connection` | Fonte: [spec.md](./spec.md), [research.md](./research.md)

Os tipos de dispositivo vivem em `hxcf-nucleo` (Princípio II) e nenhum é persistido. O único
dado persistente da feature é a opção "Iniciar com o sistema" (ver o fim deste documento), que
pertence a `hxcf-aplicativo`.

## Modelo (`Modelo`)

Variante suportada do Cloud Flight, derivada de VID/PID.

| Variante | VID | PID | Fonte |
|---|---|---|---|
| `CloudFlightAntigo` | `0x0951` | `0x16C4` | S1, S2, S3 |
| `CloudFlightNovo` | `0x0951` | `0x1723` | S2, S3 |

- Validação: `Modelo::de_ids(vid, pid) -> Option<Modelo>`; qualquer outro par → `None` e a
  entrada é ignorada (FR-006).
- Nome de exibição: "HyperX Cloud Flight" para ambas (US1 cenário 1).

## Dispositivo (`Dispositivo`)

Um receptor físico (com o headset associado).

| Campo | Tipo | Regra |
|---|---|---|
| `id` | `DispositivoId` | Caminho da coleção `0xFF53` (estável enquanto conectado); diferencia unidades |
| `modelo` | `Modelo` | Obrigatório |
| `numero_serie` | `Option<String>` | Usado só para agrupar coleções (research R4) |
| `caminho_status` | caminho HID | Coleção usage page `0xFF53` / usage `0x0303` |
| `caminho_eventos` | `Option<` caminho HID `>` | Coleção usage page `0xFFC0`; `None` quando o caminho é igual a `caminho_status` (um só canal, relatórios roteados por conteúdo) |

- Um `Dispositivo` existe somente se houver exatamente uma coleção `0xFF53` para ele (R4).

## Estado de Conexão (`EstadoConexao`)

Cinco estados, conforme FR-002 (clarificação de 2026-12-09).

| Estado | Significado | Dados |
|---|---|---|
| `NaoEncontrado` | Nenhuma coleção suportada enumerada | — |
| `SemPermissao` | Receptor enumerado, abertura negada pelo SO (Linux) | `Dispositivo` |
| `Ocupado` | Receptor enumerado, abertura recusada por outro processo | `Dispositivo` |
| `HeadsetDesligado` | Receptor aberto, headset desligado/fora de alcance | `Dispositivo` |
| `Conectado` | Receptor aberto e headset respondeu/está ligado | `Dispositivo` |

O estado é entregue à UI dentro de um [`Retrato`](#retrato-retrato).

### Escolha do receptor ativo (research R14)

O monitor guarda `receptor_ativo: Option<DispositivoId>`.

- Enquanto o receptor ativo estiver enumerado, ele é mantido, mesmo que outros apareçam.
- Sem receptor ativo (início, ou o ativo foi removido), cada candidato é aberto e recebe uma
  consulta de status. Vira ativo o primeiro, em ordem de enumeração, que responder. Se nenhum
  responder, vira ativo o primeiro em ordem de enumeração.
- Candidatos não escolhidos são fechados e não recebem mais escritas enquanto houver um ativo.
- Candidatos em `SemPermissao`/`Ocupado` só viram ativos se não houver nenhum que abra.

### Transições

```text
                 enumeração vazia (qualquer estado) ──────────────► NaoEncontrado
NaoEncontrado ── receptor enumerado ──► [abrir]
[abrir] ── PermissionDenied ──► SemPermissao   ── polling 1 s re-tenta abrir ──► [abrir]
[abrir] ── sharing violation/EBUSY ──► Ocupado  ── polling 1 s re-tenta abrir ──► [abrir]
[abrir] ── ok ──► [consulta de status, timeout 1 s]
[consulta] ── resposta 15/20 bytes ──► Conectado
[consulta] ── timeout / falha de escrita ──► HeadsetDesligado (+ Aviso se falha)
Conectado ── evento 64 03 ──► HeadsetDesligado
HeadsetDesligado ── evento 64 01 ──► [consulta]   (1 consulta, sem loop)
Conectado ── a cada 4 s, se intervalo_consulta_periodica ativo ──► [consulta]
Conectado/HeadsetDesligado ── erro de leitura (receptor ativo removido)
        ├── outro receptor presente ──► [escolha do receptor ativo] (+ Aviso)
        └── nenhum outro ──► NaoEncontrado (+ Aviso)
```

Regras:

- Reabrir após `SemPermissao`/`Ocupado` é **abrir**, nunca escrever; não viola "sem retry de
  escrita" (Princípio III).
- A consulta de status é enviada no máximo uma vez por transição de entrada em `[abrir]`, por
  evento `64 01` ou, se ativada, por ciclo de 4 s em `Conectado` (exceção de FR-008). Nunca é
  reenviada após falha.
- O monitor só emite `EventoConexao::Estado` quando o estado (ou `receptores_extras`) muda.

## Retrato (`Retrato`)

Fotografia do estado atual, entregue pelo monitor.

| Campo | Tipo | Regra |
|---|---|---|
| `estado` | `EstadoConexao` | Sempre se refere ao **receptor ativo** |
| `receptores_extras` | `usize` | Receptores suportados enumerados além do ativo; > 0 → UI informa que há mais de um |

## Erros (`ErroDispositivo`)

Erros tipados (`thiserror`), sem `unwrap`/`expect` em I/O (Princípio II).

| Variante | Origem | Vira estado? |
|---|---|---|
| `PermissaoNegada { caminho }` | `io::ErrorKind::PermissionDenied` (R8) | `SemPermissao` |
| `Ocupado { caminho }` | sharing violation / `EBUSY` (R10) | `Ocupado` |
| `Desconectado` | leitura/escrita falha com dispositivo removido | `NaoEncontrado` + `Aviso` |
| `Hid(String)` | demais erros do hidapi | `Aviso` (estado mantido) |

## Eventos (`EventoConexao`)

Emitidos pelo monitor por canal `mpsc`.

| Variante | Conteúdo |
|---|---|
| `Estado(Retrato)` | `EstadoConexao` + `receptores_extras` |
| `Aviso(ErroDispositivo)` | Erro para mostrar ao usuário com ação (FR-007) |

## Relatórios brutos (somente no módulo `protocolo`)

| Nome | Bytes | Direção | Fonte |
|---|---|---|---|
| `CONSULTA_STATUS` | `21 FF 05` + 17×`00` (20 bytes) | saída, coleção `0xFF53` | S1, S2, S3 |
| resposta de status | 15 ou 20 bytes | entrada, coleção `0xFF53` | S1, S3 |
| `EVENTO_LIGADO` | `64 01` | entrada, coleção `0xFFC0` | S1, S2 |
| `EVENTO_DESLIGADO` | `64 03` | entrada, coleção `0xFFC0` | S1, S2 |

`protocolo::interpretar(&[u8]) -> Option<Relatorio>` converte bytes em tipos de domínio; bytes
brutos não saem desse módulo.

## Início automático (`InicioAutomatico`, em `hxcf-aplicativo`) — FR-009

Não é um tipo de dispositivo; fica no app (research R15).

| Campo / regra | Valor |
|---|---|
| Estado | `ativado: bool`, **lido do SO** a cada abertura da janela; sem cópia em arquivo próprio |
| Padrão | desativado (nenhuma entrada criada até o usuário marcar a opção) |
| Windows | valor `HXCF` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` = `"<exe>" --bandeja` |
| Linux | `$XDG_CONFIG_HOME/autostart/hxcf.desktop` (padrão `~/.config/autostart/`) com `Exec="<exe>" --bandeja` |
| Ativar | cria/sobrescreve a entrada com o caminho atual do executável |
| Desativar | remove a entrada; entrada já ausente não é erro |
| Falha | `ErroInicioAutomatico` (tipado) → mensagem acionável; a opção volta ao estado lido do SO |

Transições: `Desativado ── usuário marca ──► Ativado` e `Ativado ── usuário desmarca ──►
Desativado`. Nenhuma outra ação altera a entrada.
