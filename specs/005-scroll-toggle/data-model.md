# Modelo de Dados: Habilitar/Desabilitar Scroll (Roda de Volume)

**Feature**: `005-scroll-toggle` | **Data**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

---

## 1. Entidades e Tipos de Domínio (`hxcf-nucleo`)

### `ModoScroll`

Indica qual mecanismo está controlando o bloqueio da roda de volume (FR-009):

- `PeloHeadset`: comando enviado diretamente ao headset (reservado para uso futuro caso comando
  documentado e verificado seja descoberto).
- `PeloAplicativo`: modo alternativo em que o aplicativo intercepta os eventos da roda antes do
  sistema operacional enquanto estiver em execução (FR-007).

### `MotivoIndisponibilidadeScroll`

Motivo pelo qual o controle de scroll não pode atuar no ambiente atual:

- `PlataformaSemSuporte`: o sistema operacional ou sessão não permite interceptação exclusiva do
  dispositivo sem privilégios elevados (ex.: Windows sem administrador; FR-007).
- `SemPermissao`: o nó de entrada do headset foi localizado, mas o usuário atual não tem permissão
  de acesso (ex.: regra `udev` ausente ou não recarregada no Linux).
- `DispositivoNaoEncontrado`: o headset está desconectado ou não expôs a interface de entrada de
  controle de volume.

### `DisponibilidadeScroll`

Representa a capacidade atual do bloqueio na plataforma:

- `Disponivel(ModoScroll)`
- `Indisponivel(MotivoIndisponibilidadeScroll)`

### `EstadoScroll`

Estado efetivamente confirmado do controle de scroll:

| Campo | Tipo | Descrição |
|---|---|---|
| `desabilitado` | `bool` | `true` se a roda está bloqueada; `false` se está funcionando normalmente |
| `modo` | `ModoScroll` | Modo efetivamente em uso (`PeloHeadset` ou `PeloAplicativo`) |

### `ErroScroll`

Erros tipados retornados por `BloqueadorScroll` e repassados via `EventoScroll::Erro`:

- `PlataformaSemSuporte`: tentativa de bloquear em plataforma sem suporte sem privilégios.
- `SemPermissao`: acesso negado ao dispositivo de entrada (`/dev/input/event*`).
- `DispositivoNaoEncontrado`: interface de entrada do Cloud Flight não localizada.
- `FalhaIo(String)`: falha de I/O do sistema operacional ao abrir, consultar ou aplicar `EVIOCGRAB`.

### `EventoScroll`

Eventos emitidos pelo `MonitorScroll` para a UI:

- `Atualizado(EstadoScroll)`: estado confirmado após ação manual, inicialização ou reconexão.
- `Indisponivel(MotivoIndisponibilidadeScroll)`: controle indisponível na plataforma ou sem
  permissão/dispositivo.
- `Desabilitado`: monitor inativo (ex.: funcionalidade experimental desligada ou headset fora de
  `"Conectado"`).
- `Erro(ErroScroll)`: falha ao aplicar/reaplicar estado; o estado confirmado anterior é mantido.

---

## 2. Preferências Persistidas (`hxcf-aplicativo`)

Estende `Preferencias` em `crates/hxcf-aplicativo/src/preferencias.rs` (`preferencias.conf`):

| Chave | Tipo | Padrão | Regra |
|---|---|---|---|
| `scroll_experimental` | `bool` (`sim`/`nao`) | `false` (`nao`) | Controla se a funcionalidade experimental está ativa e visível na UI (FR-004) |
| `scroll_desabilitado` | `bool` (`sim`/`nao`) | `false` (`nao`) | Última escolha do usuário; **preservada** mesmo quando `scroll_experimental` é desativada (FR-005, Clarificação Q5) |

---

## 3. Regras de Validação e Invariantes

1. Se `scroll_experimental == false`, nenhum bloqueio pode permanecer ativo: ao desativar a flag, o
   `MonitorScroll` libera o dispositivo imediatamente (SC-003), mantendo `scroll_desabilitado`
   salvo em disco.
2. O interruptor de scroll só fica habilitado quando `EstadoConexao::Conectado(_)` **e**
   `DisponibilidadeScroll::Disponivel(_)` (FR-011).
3. Ao transicionar para `Conectado` com `scroll_experimental == true` e `scroll_desabilitado == true`,
   o `MonitorScroll` tenta aplicar o bloqueio **uma única vez** (SC-002 ≤ 5 s). Em caso de erro,
   emite `EventoScroll::Erro`, mantém `EstadoScroll.desabilitado == false` e **nunca repete** em
   loop (FR-012, Constituição III).
4. Ao desconectar (`!Conectado`) ou encerrar o aplicativo (menu `"Sair"` na bandeja), qualquer grab
   ativo é liberado imediatamente.

---

## 4. Diagrama de Estados

```mermaid
stateDiagram-v2
    [*] --> ExperimentalDesligado: Início (padrão)
    ExperimentalDesligado --> Desconectado: Ativa experimental
    Desconectado --> ExperimentalDesligado: Desativa experimental (preserva preferência)

    Desconectado --> Indisponivel: Conecta + plataforma sem suporte/permissão
    Indisponivel --> Desconectado: Desconecta

    Desconectado --> ScrollHabilitado: Conecta + preferência = habilitado (ou falha ao reaplicar)
    Desconectado --> ScrollDesabilitado: Conecta + preferência = desabilitado (sucesso)

    ScrollHabilitado --> ScrollDesabilitado: Usuário desabilita (sucesso)
    ScrollDesabilitado --> ScrollHabilitado: Usuário habilita (sucesso)

    ScrollDesabilitado --> ExperimentalDesligado: Desativa experimental (libera roda imediatamente)
    ScrollDesabilitado --> Desconectado: Headset desconecta (libera grab)
    ScrollDesabilitado --> [*]: Encerra app ("Sair" na bandeja -> libera roda)
```
