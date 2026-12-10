//! Abstração do controle de áudio do sistema operacional (Windows Core Audio / Linux PulseAudio).

use std::time::Duration;

use crate::constantes::{
    ID_FABRICANTE, ID_PRODUTO_CLOUD_FLIGHT_ANTIGO, ID_PRODUTO_CLOUD_FLIGHT_NOVO,
};
use crate::volume::{ErroAudio, EstadoVolume, NivelVolume};

#[cfg(any(test, feature = "simulado"))]
pub(crate) mod simulado;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::ControleAudioSistema;
#[cfg(windows)]
pub use windows::ControleAudioSistema;

/// Valor nominal de 100% no protocolo PulseAudio/PipeWire (`PA_VOLUME_NORM`).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
const VOLUME_NORMAL_PULSE: f64 = 65536.0;

pub trait ControleAudio: Send + 'static {
    /// Lê o nível e o estado de mudo atuais do HyperX Cloud Flight no SO.
    fn ler(&mut self) -> Result<EstadoVolume, ErroAudio>;

    /// Aplica nível e estado de mudo somente no dispositivo HyperX Cloud Flight (FR-006).
    fn aplicar(&mut self, estado: EstadoVolume) -> Result<(), ErroAudio>;

    /// Aguarda até `limite` por uma notificação externa do SO.
    fn aguardar_mudanca(&mut self, limite: Duration) -> bool;
}

fn pid_suportado(pid: u16) -> bool {
    pid == ID_PRODUTO_CLOUD_FLIGHT_ANTIGO || pid == ID_PRODUTO_CLOUD_FLIGHT_NOVO
}

fn extrair_hex_4(texto: &str, prefixo: &str) -> Option<u16> {
    let inicio = texto.find(prefixo)? + prefixo.len();
    let resto = texto.get(inicio..)?;
    let hex = resto.get(..4)?;
    // Garante que não há um 5º dígito hexadecimal colado (ex.: VID_09510).
    if resto.as_bytes().get(4).is_some_and(u8::is_ascii_hexdigit) {
        return None;
    }
    u16::from_str_radix(hex, 16).ok()
}

/// Verifica se o identificador de hardware retornado pelo Windows (`IDeviceTopology`) pertence
/// exclusivamente ao HyperX Cloud Flight (`VID 0x0951` + `PID 0x16C4`/`0x1723`) (FR-006).
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn identificador_windows_suportado(id_dispositivo: &str) -> bool {
    let maiusculo = id_dispositivo.to_ascii_uppercase();
    let Some(vid) = extrair_hex_4(&maiusculo, "VID_") else {
        return false;
    };
    let Some(pid) = extrair_hex_4(&maiusculo, "PID_") else {
        return false;
    };
    vid == ID_FABRICANTE && pid_suportado(pid)
}

fn parse_id_hex(valor: &str) -> Option<u16> {
    let limpo = valor.trim();
    let sem_prefixo = limpo
        .strip_prefix("0x")
        .or_else(|| limpo.strip_prefix("0X"))
        .unwrap_or(limpo);
    if sem_prefixo.is_empty() || sem_prefixo.len() > 4 {
        return None;
    }
    u16::from_str_radix(sem_prefixo, 16).ok()
}

/// Verifica se as propriedades `device.vendor.id` e `device.product.id` de um sink PulseAudio
/// pertencem exclusivamente ao HyperX Cloud Flight (FR-006).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn propriedades_linux_suportadas(
    vendor_id: Option<&str>,
    product_id: Option<&str>,
) -> bool {
    let Some(vid) = vendor_id.and_then(parse_id_hex) else {
        return false;
    };
    let Some(pid) = product_id.and_then(parse_id_hex) else {
        return false;
    };
    vid == ID_FABRICANTE && pid_suportado(pid)
}

/// Converte o volume médio do PulseAudio (`PA_VOLUME_NORM = 65536`) em `NivelVolume` (0–100%).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn nivel_de_pulse(bruto: u32) -> NivelVolume {
    let pct = ((f64::from(bruto) / VOLUME_NORMAL_PULSE) * 100.0).round();
    NivelVolume::limitar(pct.clamp(0.0, 100.0) as u8)
}

/// Converte `NivelVolume` (0–100%) para o valor bruto esperado pelo PulseAudio (`PA_VOLUME_NORM = 65536`).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub(crate) fn pulse_de_nivel(nivel: NivelVolume) -> u32 {
    ((f64::from(nivel.valor()) / 100.0) * VOLUME_NORMAL_PULSE).round() as u32
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn identifica_apenas_cloud_flight_no_windows() {
        assert!(identificador_windows_suportado(
            r"{2}.\\?\usb#vid_0951&pid_16c4&mi_00#7&1234&0&0000#{guid}"
        ));
        assert!(identificador_windows_suportado(
            r"USB\VID_0951&PID_1723\00000000"
        ));
        // Outros modelos HyperX (ex.: Cloud Flight S / Cloud II Wireless) e outros fabricantes.
        assert!(!identificador_windows_suportado(
            r"USB\VID_0951&PID_16EA\00000000"
        ));
        assert!(!identificador_windows_suportado(
            r"USB\VID_0951&PID_1718\00000000"
        ));
        assert!(!identificador_windows_suportado(
            r"USB\VID_046D&PID_16C4\00000000"
        ));
        assert!(!identificador_windows_suportado(
            r"USB\VID_09510&PID_16C4\00000000"
        ));
        assert!(!identificador_windows_suportado("HDAUDIO\\FUNC_01"));
    }

    #[test]
    fn identifica_apenas_cloud_flight_no_linux() {
        assert!(propriedades_linux_suportadas(Some("0951"), Some("16c4")));
        assert!(propriedades_linux_suportadas(Some("0x0951"), Some("1723")));
        assert!(!propriedades_linux_suportadas(Some("0951"), Some("16ea")));
        assert!(!propriedades_linux_suportadas(Some("046d"), Some("16c4")));
        assert!(!propriedades_linux_suportadas(Some("0951"), None));
        assert!(!propriedades_linux_suportadas(None, Some("1723")));
        assert!(!propriedades_linux_suportadas(Some("09510"), Some("16c4")));
    }

    #[test]
    fn conversao_pulseaudio_preserva_precisao_e_limites() {
        assert_eq!(nivel_de_pulse(0), NivelVolume::MINIMO);
        assert_eq!(nivel_de_pulse(65536), NivelVolume::MAXIMO);
        assert_eq!(nivel_de_pulse(90000), NivelVolume::MAXIMO);

        for pct in [0_u8, 1, 15, 35, 50, 60, 99, 100] {
            let nivel = NivelVolume::limitar(pct);
            let convertido = nivel_de_pulse(pulse_de_nivel(nivel));
            assert_eq!(convertido, nivel, "ida e volta para {pct}%");
        }
    }
}
