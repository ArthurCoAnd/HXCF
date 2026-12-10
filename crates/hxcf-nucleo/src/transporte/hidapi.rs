//! Transporte real via `hidapi` (hidraw no Linux, API nativa no Windows).

use std::ffi::CString;
use std::time::Duration;

use hidapi::{HidApi, HidDevice, HidError};

use super::{Canal, EntradaHid, Transporte};
use crate::ErroDispositivo;

fn erro_hid(e: HidError) -> ErroDispositivo {
    ErroDispositivo::Hid(e.to_string())
}

pub struct TransporteHidapi {
    api: HidApi,
}

impl TransporteHidapi {
    pub fn novo() -> Result<Self, ErroDispositivo> {
        HidApi::new().map(|api| Self { api }).map_err(erro_hid)
    }
}

impl Transporte for TransporteHidapi {
    fn enumerar(&mut self) -> Result<Vec<EntradaHid>, ErroDispositivo> {
        self.api.refresh_devices().map_err(erro_hid)?;
        Ok(self
            .api
            .device_list()
            .map(|d| EntradaHid {
                vid: d.vendor_id(),
                pid: d.product_id(),
                pagina_uso: d.usage_page(),
                uso: d.usage(),
                numero_serie: d
                    .serial_number()
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
                caminho: d.path().to_string_lossy().into_owned(),
            })
            .collect())
    }

    fn abrir(&mut self, caminho: &str) -> Result<Box<dyn Canal>, ErroDispositivo> {
        #[cfg(target_os = "linux")]
        verificar_acesso_linux(caminho)?;
        let caminho_c =
            CString::new(caminho).map_err(|_| ErroDispositivo::Hid("caminho inválido".into()))?;
        match self.api.open_path(&caminho_c) {
            Ok(d) => Ok(Box::new(CanalHidapi(d))),
            Err(e) => Err(erro_abertura(caminho, e)),
        }
    }
}

/// Distingue "sem permissão" de "não encontrado" pelo erro tipado do SO (research R8).
#[cfg(target_os = "linux")]
fn verificar_acesso_linux(caminho: &str) -> Result<(), ErroDispositivo> {
    const EBUSY: i32 = 16;
    match std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(caminho)
    {
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            Err(ErroDispositivo::PermissaoNegada {
                caminho: caminho.into(),
            })
        }
        Err(e) if e.raw_os_error() == Some(EBUSY) => Err(ErroDispositivo::Ocupado {
            caminho: caminho.into(),
        }),
        // Outros erros ficam para o hidapi reportar.
        _ => Ok(()),
    }
}

#[cfg(windows)]
fn erro_abertura(caminho: &str, e: HidError) -> ErroDispositivo {
    const ERROR_SHARING_VIOLATION: i32 = 32;
    // O backend nativo não expõe o código Win32 no HidError; lido logo após a falha (research R10).
    if std::io::Error::last_os_error().raw_os_error() == Some(ERROR_SHARING_VIOLATION) {
        return ErroDispositivo::Ocupado {
            caminho: caminho.into(),
        };
    }
    erro_hid(e)
}

#[cfg(not(windows))]
fn erro_abertura(_caminho: &str, e: HidError) -> ErroDispositivo {
    erro_hid(e)
}

struct CanalHidapi(HidDevice);

impl Canal for CanalHidapi {
    fn escrever(&mut self, relatorio: &[u8]) -> Result<(), ErroDispositivo> {
        self.0.write(relatorio).map(|_| ()).map_err(erro_hid)
    }

    fn ler(&mut self, tempo_limite: Duration) -> Result<Option<Vec<u8>>, ErroDispositivo> {
        let mut buffer = [0u8; 64];
        let ms = i32::try_from(tempo_limite.as_millis()).unwrap_or(i32::MAX);
        let lidos = self.0.read_timeout(&mut buffer, ms).map_err(erro_hid)?;
        Ok((lidos > 0).then(|| buffer[..lidos].to_vec()))
    }
}
