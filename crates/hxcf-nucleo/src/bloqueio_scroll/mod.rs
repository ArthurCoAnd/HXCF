//! Abstração de plataforma para bloquear exclusivamente a roda de volume do HyperX Cloud Flight.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(any(test, feature = "simulado"))]
pub mod simulado;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::BloqueadorScrollSistema;
#[cfg(windows)]
pub use windows::BloqueadorScrollSistema;

#[cfg(any(target_os = "linux", test))]
use crate::constantes::{
    ID_FABRICANTE, ID_PRODUTO_CLOUD_FLIGHT_ANTIGO, ID_PRODUTO_CLOUD_FLIGHT_NOVO,
};
use crate::scroll::{DisponibilidadeScroll, ErroScroll, EstadoScroll};

#[cfg(any(target_os = "linux", test))]
const KEY_VOLUMEDOWN: usize = 114;
#[cfg(any(target_os = "linux", test))]
const KEY_VOLUMEUP: usize = 115;

/// Contrato de plataforma para interceptar/liberar a roda de volume do headset.
pub trait BloqueadorScroll: Send {
    fn disponibilidade(&self) -> DisponibilidadeScroll;
    fn definir_desabilitado(&mut self, desabilitado: bool) -> Result<EstadoScroll, ErroScroll>;
}

/// Verifica se os valores hexadecimais de `id/vendor` e `id/product` do sysfs correspondem
/// exclusivamente ao HyperX Cloud Flight (antigo `0x16C4` ou novo `0x1723`).
#[cfg(any(target_os = "linux", test))]
pub(crate) fn eh_dispositivo_cloud_flight(vendor_hex: &str, product_hex: &str) -> bool {
    let Ok(vid) = u16::from_str_radix(vendor_hex.trim(), 16) else {
        return false;
    };
    let Ok(pid) = u16::from_str_radix(product_hex.trim(), 16) else {
        return false;
    };
    vid == ID_FABRICANTE
        && (pid == ID_PRODUTO_CLOUD_FLIGHT_ANTIGO || pid == ID_PRODUTO_CLOUD_FLIGHT_NOVO)
}

/// Verifica no bitmask `EV_KEY` (retornado por `EVIOCGBIT(EV_KEY)`) se o nó suporta
/// `KEY_VOLUMEDOWN` (114) e `KEY_VOLUMEUP` (115).
#[cfg(any(target_os = "linux", test))]
pub(crate) fn suporta_teclas_volume(bits_ev_key: &[u8]) -> bool {
    bit_ativo(bits_ev_key, KEY_VOLUMEDOWN) && bit_ativo(bits_ev_key, KEY_VOLUMEUP)
}

#[cfg(any(target_os = "linux", test))]
fn bit_ativo(bits: &[u8], codigo: usize) -> bool {
    let byte = codigo / 8;
    let bit = codigo % 8;
    bits.get(byte).is_some_and(|b| (b & (1 << bit)) != 0)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn identifica_apenas_cloud_flight_por_vid_pid() {
        assert!(eh_dispositivo_cloud_flight("0951\n", "16c4\n"));
        assert!(eh_dispositivo_cloud_flight("0951", "1723"));
        assert!(!eh_dispositivo_cloud_flight("0951", "16e4"));
        assert!(!eh_dispositivo_cloud_flight("046d", "16c4"));
        assert!(!eh_dispositivo_cloud_flight("invalido", "1723"));
    }

    #[test]
    fn detecta_teclas_de_volume_no_bitmask_ev_key() {
        let mut bits = [0u8; 32];
        assert!(!suporta_teclas_volume(&bits));

        bits[KEY_VOLUMEDOWN / 8] |= 1 << (KEY_VOLUMEDOWN % 8);
        assert!(!suporta_teclas_volume(&bits));

        bits[KEY_VOLUMEUP / 8] |= 1 << (KEY_VOLUMEUP % 8);
        assert!(suporta_teclas_volume(&bits));
    }
}
