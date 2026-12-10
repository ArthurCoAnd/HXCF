//! Núcleo do HXCF: comunicação com o HyperX Cloud Flight, sem dependência de UI.
//! A API pública está descrita em `specs/001-device-connection/contracts/core-api.md` e, para a
//! bateria, em `specs/002-battery-level/contracts/core-api.md`.

mod audio;
mod bateria;
mod constantes;
mod erro;
mod estado;
mod modelo;
mod monitor;
mod protocolo;
mod transporte;
mod volume;

#[cfg(any(test, feature = "simulado"))]
pub use audio::simulado::{AlavancaAudioSimulado, ControleAudioSimulado, controle_audio_simulado};
pub use audio::{ControleAudio, ControleAudioSistema};
pub use bateria::{Bateria, EstadoCarga, NivelBateria};
pub use erro::ErroDispositivo;
pub use estado::{EstadoConexao, EventoConexao, Retrato};
pub use modelo::{Dispositivo, DispositivoId, Modelo};
pub use monitor::{ConfigMonitor, Monitor};
pub use transporte::hidapi::TransporteHidapi;
#[cfg(any(test, feature = "simulado"))]
pub use transporte::simulado::{ControleSimulado, TransporteSimulado, transporte_simulado};
pub use transporte::{Canal, EntradaHid, Transporte};
pub use volume::{
    ControladorArraste, ControleMonitorVolume, ErroAudio, EstadoVolume, EventoAudio, MonitorVolume,
    NivelVolume,
};
