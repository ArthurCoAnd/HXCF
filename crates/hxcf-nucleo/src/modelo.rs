use crate::constantes::{
    ID_FABRICANTE, ID_PRODUTO_CLOUD_FLIGHT_ANTIGO, ID_PRODUTO_CLOUD_FLIGHT_NOVO,
};

/// Variante suportada do HyperX Cloud Flight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Modelo {
    CloudFlightAntigo,
    CloudFlightNovo,
}

impl Modelo {
    /// Só os pares VID/PID documentados são aceitos (FR-006).
    pub fn de_ids(vid: u16, pid: u16) -> Option<Modelo> {
        match (vid, pid) {
            (ID_FABRICANTE, ID_PRODUTO_CLOUD_FLIGHT_ANTIGO) => Some(Modelo::CloudFlightAntigo),
            (ID_FABRICANTE, ID_PRODUTO_CLOUD_FLIGHT_NOVO) => Some(Modelo::CloudFlightNovo),
            _ => None,
        }
    }

    pub fn nome(&self) -> &'static str {
        "HyperX Cloud Flight"
    }
}

/// Identifica um receptor enquanto ele estiver conectado (caminho da coleção de status).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DispositivoId(pub(crate) String);

impl DispositivoId {
    pub fn como_texto(&self) -> &str {
        &self.0
    }
}

/// Um receptor físico com o headset associado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispositivo {
    pub id: DispositivoId,
    pub modelo: Modelo,
    pub(crate) caminho_status: String,
    /// `None` quando os eventos chegam pelo mesmo caminho do status (um só canal).
    pub(crate) caminho_eventos: Option<String>,
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aceita_so_os_pids_documentados() {
        assert_eq!(
            Modelo::de_ids(0x0951, 0x16C4),
            Some(Modelo::CloudFlightAntigo)
        );
        assert_eq!(
            Modelo::de_ids(0x0951, 0x1723),
            Some(Modelo::CloudFlightNovo)
        );
        assert_eq!(Modelo::de_ids(0x0951, 0x16DF), None, "outro HyperX");
        assert_eq!(Modelo::de_ids(0x03F0, 0x16C4), None, "outro VID");
    }
}
