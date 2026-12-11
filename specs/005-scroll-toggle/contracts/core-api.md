# Contrato da API do Núcleo: Scroll (`hxcf-nucleo`)

**Feature**: `005-scroll-toggle` | **Data**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

Todos os identificadores seguem o Princípio VI (português, sem acentos nem cedilha, RFC 430).

---

## 1. Tipos Públicos Exportados por `hxcf_nucleo`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoScroll {
    PeloHeadset,
    PeloAplicativo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoIndisponibilidadeScroll {
    PlataformaSemSuporte,
    SemPermissao,
    DispositivoNaoEncontrado,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisponibilidadeScroll {
    Disponivel(ModoScroll),
    Indisponivel(MotivoIndisponibilidadeScroll),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoScroll {
    pub desabilitado: bool,
    pub modo: ModoScroll,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroScroll {
    #[error("bloqueio de scroll indisponível nesta plataforma sem privilégios de administrador")]
    PlataformaSemSuporte,
    #[error("sem permissão para acessar o controle de scroll do headset")]
    SemPermissao,
    #[error("controle de scroll do headset não encontrado")]
    DispositivoNaoEncontrado,
    #[error("falha de E/S ao configurar o bloqueio de scroll: {0}")]
    FalhaIo(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoScroll {
    Atualizado(EstadoScroll),
    Indisponivel(MotivoIndisponibilidadeScroll),
    Desabilitado,
    Erro(ErroScroll),
}
```

---

## 2. Trait de Plataforma e Implementação do Sistema

```rust
pub trait BloqueadorScroll: Send {
    /// Verifica se o bloqueio de scroll é suportado e acessível no ambiente atual.
    fn disponibilidade(&self) -> DisponibilidadeScroll;

    /// Aplica (`true` = bloquear roda) ou remove (`false` = liberar roda) o bloqueio.
    /// Retorna o estado efetivamente confirmado em caso de sucesso.
    fn definir_desabilitado(&mut self, desabilitado: bool) -> Result<EstadoScroll, ErroScroll>;
}

/// Selecionado por `#[cfg(target_os = ...)]`:
/// - `linux`: `evdev` (`/sys/class/input/event*` + `EVIOCGBIT` + `EVIOCGRAB`)
/// - `windows`: reporta `Indisponivel(PlataformaSemSuporte)` e `Err(ErroScroll::PlataformaSemSuporte)`
pub struct BloqueadorScrollSistema { /* ... */ }

impl BloqueadorScrollSistema {
    pub fn novo() -> Self;
}
```

### Garantias de Segurança (`BloqueadorScrollSistema`)

- **Nenhuma escrita HID** é enviada ao headset.
- No Linux, apenas nós `event*` cujo sysfs corresponda a `ID_FABRICANTE` (`0x0951`) e
  `ID_PRODUTO_CLOUD_FLIGHT_ANTIGO` (`0x16C4`) ou `ID_PRODUTO_CLOUD_FLIGHT_NOVO` (`0x1723`) e que
  suportem `KEY_VOLUMEUP`/`KEY_VOLUMEDOWN` podem receber `EVIOCGRAB`.
- `Drop` de `BloqueadorScrollSistema` libera o descritor de arquivo e o grab automaticamente.
- Nenhum `unwrap()` ou `expect()` em caminhos de I/O.

---

## 3. Monitor Assíncrono (`MonitorScroll` e `ControleMonitorScroll`)

```rust
pub struct MonitorScroll { /* ... */ }

#[derive(Clone)]
pub struct ControleMonitorScroll { /* ... */ }

impl MonitorScroll {
    pub fn iniciar<B: BloqueadorScroll + 'static>(
        bloqueador: B,
        experimental_inicial: bool,
        desabilitado_inicial: bool,
    ) -> Self;

    pub fn controle(&self) -> ControleMonitorScroll;
    pub fn eventos(&self) -> &std::sync::mpsc::Receiver<EventoScroll>;
}

impl ControleMonitorScroll {
    pub fn atualizar_conexao(&self, conectado: bool);
    pub fn definir_experimental(&self, ativado: bool);
    pub fn definir_desabilitado(&self, desabilitado: bool);
    /// Libera o bloqueio ativo e encerra a thread do monitor de forma limpa.
    pub fn encerrar(&self);
}
```

### Regras Comportamentais de `MonitorScroll`

1. Quando `conectado == false` ou `experimental == false`, qualquer bloqueio ativo é liberado e o
   monitor emite `EventoScroll::Desabilitado` (não mantendo o grab ativo).
2. Ao entrar em `conectado == true` com `experimental == true`:
   - Consulta `bloqueador.disponibilidade()`. Se `Indisponivel(motivo)`, emite
     `EventoScroll::Indisponivel(motivo)`.
   - Se `Disponivel(modo)` e `desabilitado_preferido == true`, tenta aplicar `definir_desabilitado(true)`
     **uma única vez**. Se falhar, emite `EventoScroll::Erro(e)` seguido de
     `EventoScroll::Atualizado(EstadoScroll { desabilitado: false, modo })` — nunca repete em loop.
3. Em chamada manual `definir_desabilitado(novo)`:
   - Em falha, emite `EventoScroll::Erro(e)` e mantém o último `EstadoScroll` confirmado.

---

## 4. Suporte a Testes Sem Hardware (`#[cfg(any(test, feature = "simulado"))]`)

```rust
pub struct BloqueadorScrollSimulado { /* ... */ }
pub struct AlavancaScrollSimulado { /* ... */ }

pub fn bloqueador_scroll_simulado() -> (BloqueadorScrollSimulado, AlavancaScrollSimulado);
```

Permite simular em testes unitários/integração:
- `disponibilidade` (`Disponivel(PeloAplicativo)` / `Disponivel(PeloHeadset)` / `Indisponivel(...)`);
- `erro_ao_aplicar: Option<ErroScroll>` (falha pontual ou persistente);
- inspeção do número de chamadas e do último estado aplicado.
