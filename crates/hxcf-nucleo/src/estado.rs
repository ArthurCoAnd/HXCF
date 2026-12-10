use crate::{Bateria, Dispositivo, ErroDispositivo};

/// Estado de conexão do receptor ativo (FR-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoConexao {
    NaoEncontrado,
    SemPermissao(Dispositivo),
    Ocupado(Dispositivo),
    HeadsetDesligado(Dispositivo),
    Conectado(Dispositivo),
}

/// Fotografia do estado atual, entregue pelo monitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retrato {
    pub estado: EstadoConexao,
    pub receptores_extras: usize,
    /// `Some` só em `Conectado` e após a primeira leitura válida (FR-006).
    pub bateria: Option<Bateria>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoConexao {
    Estado(Retrato),
    Aviso(ErroDispositivo),
}
