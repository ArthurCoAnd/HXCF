//! Transporte HID abstrato, para trocar o hardware por uma simulação nos testes.

use std::time::Duration;

use crate::ErroDispositivo;

pub(crate) mod hidapi;
#[cfg(any(test, feature = "simulado"))]
pub(crate) mod simulado;

pub trait Transporte: Send + 'static {
    /// Lista as coleções HID presentes (somente leitura).
    fn enumerar(&mut self) -> Result<Vec<EntradaHid>, ErroDispositivo>;
    /// Abre uma coleção; falta de permissão e dispositivo ocupado viram erros tipados.
    fn abrir(&mut self, caminho: &str) -> Result<Box<dyn Canal>, ErroDispositivo>;
}

pub trait Canal: Send {
    fn escrever(&mut self, relatorio: &[u8]) -> Result<(), ErroDispositivo>;
    /// `Ok(None)` quando nada chega dentro do tempo limite.
    fn ler(&mut self, tempo_limite: Duration) -> Result<Option<Vec<u8>>, ErroDispositivo>;
}

/// Uma coleção HID como o sistema a enumera.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntradaHid {
    pub vid: u16,
    pub pid: u16,
    pub pagina_uso: u16,
    pub uso: u16,
    pub numero_serie: Option<String>,
    pub caminho: String,
}
