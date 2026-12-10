# Contract: API Pública de Volume (`hxcf-nucleo`)

Acréscimos à API pública de `hxcf-nucleo` para a feature `003-volume-control`. Segue a
Constituição (Princípios II, III, IV e VI): nenhum tipo ou handle específico do SO vaza para a
UI; todo I/O retorna `Result` com erro tipado; 100% testável sem hardware nem servidor de áudio.

## Reexportações em `hxcf_nucleo`

```rust
pub use audio::{ControleAudio, ControleAudioSistema};
#[cfg(any(test, feature = "simulado"))]
pub use audio::simulado::{AlavancaAudioSimulado, ControleAudioSimulado, controle_audio_simulado};
pub use volume::{
    ControladorArraste, ErroAudio, EstadoVolume, EventoAudio, MonitorVolume, NivelVolume,
};
```

## Tipos de Domínio (`volume.rs`)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NivelVolume(u8);

impl NivelVolume {
    pub const MINIMO: Self = Self(0);
    pub const MAXIMO: Self = Self(100);

    pub fn novo(valor: u8) -> Option<Self>;
    pub fn limitar(valor: u8) -> Self;
    pub fn de_fracao(fracao: f32) -> Self;
    pub fn valor(self) -> u8;
    pub fn fracao(self) -> f32;
    pub fn ajustar(self, delta: i8) -> Self;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoVolume {
    pub nivel: NivelVolume,
    pub silenciado: bool,
}

impl EstadoVolume {
    /// FR-003: mover para > 0% enquanto silenciado reativa automaticamente;
    /// ajustar para 0% não ativa mudo automaticamente.
    pub fn aplicar_nivel(self, nivel: NivelVolume) -> Self;

    /// FR-003: alterna mudo preservando `nivel`.
    pub fn alternar_silenciado(self) -> Self;
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroAudio {
    #[error("saída de áudio do HyperX Cloud Flight indisponível")]
    Indisponivel,
    #[error("falha ao ler o volume do headset: {0}")]
    FalhaLeitura(String),
    #[error("falha ao aplicar o volume do headset: {0}")]
    FalhaEscrita(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoAudio {
    Atualizado(EstadoVolume),
    Indisponivel,
    Desabilitado,
    Erro(ErroAudio),
}

/// Limitador puro de frequência para arraste do slider sem fila de valores intermediários (FR-002).
#[derive(Debug, Clone)]
pub struct ControladorArraste { /* ... */ }

impl ControladorArraste {
    pub const INTERVALO_PADRAO: Duration = Duration::from_millis(50);

    pub fn novo(intervalo: Duration) -> Self;
    pub fn ao_arrastar(&mut self, nivel: NivelVolume, agora: Instant) -> Option<NivelVolume>;
    pub fn ao_soltar(&mut self, agora: Instant) -> Option<NivelVolume>;
    pub fn cancelar(&mut self);
}

impl Default for ControladorArraste {
    fn default() -> Self {
        Self::novo(Self::INTERVALO_PADRAO)
    }
}
```

## Trait de Transporte de Áudio (`audio/mod.rs`)

```rust
pub trait ControleAudio: Send + 'static {
    /// Lê o nível e o estado de mudo atuais do HyperX Cloud Flight no SO.
    /// Retorna `Err(ErroAudio::Indisponivel)` se o endpoint não existir ou estiver desabilitado.
    fn ler(&mut self) -> Result<EstadoVolume, ErroAudio>;

    /// Aplica nível e estado de mudo somente no dispositivo HyperX Cloud Flight (FR-006).
    fn aplicar(&mut self, estado: EstadoVolume) -> Result<(), ErroAudio>;

    /// Aguarda até `limite` por uma notificação externa do SO (roda física, mixer do sistema,
    /// endpoint adicionado/removido). Retorna `true` se houve evento ou `false` por timeout.
    fn aguardar_mudanca(&mut self, limite: Duration) -> bool;
}
```

**Garantias do trait e implementações de plataforma (`ControleAudioSistema`)**:
- Só opera sobre endpoints cujo VID/PID corresponda às constantes em `constantes.rs` (`0x0951` + `0x16C4` ou `0x1723`). Nunca altera o dispositivo padrão nem outro dispositivo de áudio (FR-006, SC-004).
- Não usa `unwrap()`/`expect()` em caminhos de I/O.
- `ControleAudioSistema::novo() -> Result<Self, ErroAudio>` não envia nenhuma escrita ao SO (FR-007). Se o subsistema de áudio do SO não puder ser iniciado na abertura, o aplicativo deve degradar com segurança (mantendo conexão e bateria ativas e exibindo o cartão de volume como indisponível com aviso acionável — FR-008).

## Transporte Simulado para Testes (`audio/simulado.rs`)

Disponível com `#[cfg(any(test, feature = "simulado"))]`:

```rust
pub fn controle_audio_simulado(
    inicial: Result<EstadoVolume, ErroAudio>,
) -> (ControleAudioSimulado, AlavancaAudioSimulado);

impl AlavancaAudioSimulado {
    /// Altera o estado externo (ex.: roda física ou mixer do SO) e acorda `aguardar_mudanca`.
    pub fn definir_externo(&self, estado: Result<EstadoVolume, ErroAudio>);
    /// Programa o resultado da próxima chamada a `aplicar()` (ex.: `Err(ErroAudio::FalhaEscrita(...))`).
    pub fn programar_erro_escrita(&self, erro: Option<ErroAudio>);
    /// Retorna o histórico de estados passados a `aplicar()` (para verificar FR-007 e ausência de retry).
    pub fn escritas(&self) -> Vec<EstadoVolume>;
}
```

## Monitor de Volume (`MonitorVolume`)

```rust
pub struct MonitorVolume { /* ... */ }

impl MonitorVolume {
    /// Inicia a thread de acompanhamento de volume no estado `Desabilitado` (até a 001 informar
    /// `Conectado`). Nunca aplica volume ao iniciar (FR-007).
    pub fn iniciar<C: ControleAudio>(controle: C) -> Self;

    /// Canal de eventos para o aplicativo (mesmo padrão de `Monitor::eventos`).
    pub fn eventos(&self) -> &Receiver<EventoAudio>;

    /// Atualiza se o headset está `Conectado` segundo a feature 001 (FR-005).
    /// Ao entrar em `Conectado`, faz apenas leitura (`ler()`).
    /// Ao sair de `Conectado`, emite `EventoAudio::Desabilitado` e descarta escritas pendentes.
    pub fn atualizar_conexao(&self, conectado: bool);

    /// Ação explícita do usuário: define o nível de volume (aplica regra FR-003 de auto-reativar
    /// se `nivel > 0` e estava silenciado). Ignorado se não estiver conectado.
    pub fn definir_nivel(&self, nivel: NivelVolume);

    /// Ação explícita do usuário: alterna ou define o estado silenciado (FR-003).
    /// Ignorado se não estiver conectado.
    pub fn definir_silenciado(&self, silenciado: bool);

    /// Encerra a thread com segurança.
    pub fn parar(self);
}
```

**Regras de comportamento do `MonitorVolume`**:
1. **Somente leitura ao abrir/conectar (FR-007)**: `iniciar()` e `atualizar_conexao(true)` apenas chamam `ler()`.
2. **Sem repetição em loop após falha (FR-008, Constituição III)**: se `aplicar()` retornar `Err(e)`, o monitor emite `EventoAudio::Erro(e)` seguido de `EventoAudio::Atualizado(ultimo_conhecido)` (para garantir reversão da UI) e **não** reenvia a escrita.
3. **Coalescência de comandos**: se múltiplos `definir_nivel` chegarem enquanto uma escrita está em andamento, apenas o valor mais recente é aplicado (sem fila acumulada).
4. **Reação a mudanças externas (FR-004, SC-003)**: ao acordar de `aguardar_mudanca`, relê o estado via `ler()` e emite `EventoAudio::Atualizado` (ou `Indisponivel`) se mudou.
