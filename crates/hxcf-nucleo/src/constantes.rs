//! Identificadores e relatórios HID do HyperX Cloud Flight.
//!
//! Fontes (ver `specs/001-device-connection/research.md`):
//! - S1: <https://github.com/srn/hyperx-cloud-flight-wireless> — `index.js`
//! - S2: <https://github.com/kondinskis/hyperx-cloud-flight> — `src/cloud_flight.rs`
//! - S3: <https://github.com/Sapd/HeadsetControl> — `lib/devices/hyperx_cloud_flight.hpp`

/// VID da Kingston/HyperX. Fontes: S1, S2, S3.
pub(crate) const ID_FABRICANTE: u16 = 0x0951;
/// Cloud Flight ("old"). Fontes: S1, S2, S3.
pub(crate) const ID_PRODUTO_CLOUD_FLIGHT_ANTIGO: u16 = 0x16C4;
/// Cloud Flight ("new"). Fontes: S2, S3.
pub(crate) const ID_PRODUTO_CLOUD_FLIGHT_NOVO: u16 = 0x1723;

/// Coleção de status/bateria (usage page): `0xFF53` no PID `0x16C4` (fonte: S1); `0xFF90` no
/// PID `0x1723`, que não tem `0xFF53` — nenhuma fonte cita; verificado em hardware (Windows,
/// 2026-12-09): a consulta `21 FF 05` nessa coleção recebe a resposta de 20 bytes.
pub(crate) const PAGINAS_USO_STATUS: [u16; 2] = [0xFF53, 0xFF90];
/// Coleção de status/bateria (usage). Fonte: S1.
pub(crate) const USO_STATUS: u16 = 0x0303;
/// Coleção dos eventos de ligar/desligar e mudo (relatórios de 2 bytes). Fonte: S1 (comentários).
pub(crate) const PAGINA_USO_EVENTOS: u16 = 0xFFC0;

/// Consulta de status: `21 FF 05` + 17 zeros. Não altera configuração. Fontes: S1, S2, S3.
pub(crate) const CONSULTA_STATUS: [u8; 20] = [
    0x21, 0xFF, 0x05, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
/// Tamanhos válidos da resposta à consulta de status. Fontes: S1, S3.
pub(crate) const TAMANHOS_RESPOSTA_STATUS: [usize; 2] = [15, 20];

/// Headset ligado. Fontes: S1, S2.
pub(crate) const EVENTO_LIGADO: [u8; 2] = [0x64, 0x01];
/// Headset desligado. Fontes: S1, S2.
pub(crate) const EVENTO_DESLIGADO: [u8; 2] = [0x64, 0x03];

// Bateria (feature 002, ver `specs/002-battery-level/research.md` R1–R4). Os bytes 3–4 da resposta
// de status são a tensão em mV, big-endian. Valores da S3 (HeadsetControl, GPL-3.0): só a fórmula
// foi reimplementada aqui, sem código copiado.

/// Acima disto o headset está carregando e não informa porcentagem (`0x100B`). Fonte: S3.
pub(crate) const LIMITE_CARREGANDO_MV: u16 = 4107;
/// Acima disto a bateria está cheia (100%). Fonte: S3.
pub(crate) const LIMITE_CHEIO_MV: u16 = 3975;
/// Até este valor vale a conversão linear; acima, o polinômio. Fonte: S3.
pub(crate) const LIMITE_LINEAR_MV: u16 = 3648;
/// Coeficientes do polinômio de 4º grau, de v⁰ a v⁴ (v em mV). Fonte: S3.
pub(crate) const COEFICIENTES_CURVA: [f64; 5] =
    [5452299.0, -5706.256, 2.238321, -3.900299e-4, 2.547505e-8];
/// Fator do ramo linear (% por mV). Fonte: S3.
pub(crate) const FATOR_LINEAR: f64 = 0.00125;
/// Bytes altos (byte 3) aceitos; outros são descartados. Fonte: S1.
pub(crate) const BYTE_ALTO_VALIDOS: [u8; 3] = [0x0E, 0x0F, 0x10];
/// Byte alto que indica carga ou "100%, sem carregar". Fontes: S1, S3.
pub(crate) const BYTE_ALTO_CARGA: u8 = 0x10;
