//! Núcleo do HXCF: comunicação com o HyperX Cloud Flight, sem dependência de UI.
//! A API pública está descrita em `specs/001-device-connection/contracts/core-api.md` e, para a
//! bateria, em `specs/002-battery-level/contracts/core-api.md`.

mod audio;
mod bateria;
mod bloqueio_scroll;
mod constantes;
mod erro;
mod estado;
mod modelo;
mod monitor;
mod protocolo;
mod scroll;
mod transporte;
mod volume;

#[cfg(any(test, feature = "simulado"))]
pub use audio::simulado::{AlavancaAudioSimulado, ControleAudioSimulado, controle_audio_simulado};
pub use audio::{ControleAudio, ControleAudioSistema};
pub use bateria::{Bateria, EstadoCarga, NivelBateria};
#[cfg(any(test, feature = "simulado"))]
pub use bloqueio_scroll::simulado::{
    AlavancaScrollSimulado, BloqueadorScrollSimulado, bloqueador_scroll_simulado,
};
pub use bloqueio_scroll::{BloqueadorScroll, BloqueadorScrollSistema};
pub use erro::ErroDispositivo;
pub use estado::{EstadoConexao, EventoConexao, Retrato};
pub use modelo::{Dispositivo, DispositivoId, Modelo};
pub use monitor::{ConfigMonitor, Monitor};
pub use scroll::{
    ControleMonitorScroll, DisponibilidadeScroll, ErroScroll, EstadoScroll, EventoScroll,
    ModoScroll, MonitorScroll, MotivoIndisponibilidadeScroll,
};
pub use transporte::hidapi::TransporteHidapi;
#[cfg(any(test, feature = "simulado"))]
pub use transporte::simulado::{ControleSimulado, TransporteSimulado, transporte_simulado};
pub use transporte::{Canal, EntradaHid, Transporte};
pub use volume::{
    ControladorArraste, ControleMonitorVolume, ErroAudio, EstadoVolume, EventoAudio, MonitorVolume,
    NivelVolume,
};
