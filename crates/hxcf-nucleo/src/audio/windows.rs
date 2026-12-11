//! Controle de áudio no Windows via Core Audio / WASAPI (`IMMDeviceEnumerator` +
//! `IDeviceTopology` + `IAudioEndpointVolume`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use windows::Win32::Foundation::{PROPERTYKEY, RPC_E_CHANGED_MODE};
use windows::Win32::Media::Audio::Endpoints::{
    IAudioEndpointVolume, IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl,
};
use windows::Win32::Media::Audio::{
    AUDIO_VOLUME_NOTIFICATION_DATA, DEVICE_STATE, DEVICE_STATE_ACTIVE, EDataFlow, ERole,
    IDeviceTopology, IMMDevice, IMMDeviceEnumerator, IMMNotificationClient,
    IMMNotificationClient_Impl, IPart, MMDeviceEnumerator, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};
use windows::core::{GUID, Interface, PCWSTR, Result as WinResult, implement};

use super::{ControleAudio, identificador_windows_suportado};
use crate::volume::{ErroAudio, EstadoVolume, NivelVolume};

/// Identifica escritas feitas pelo próprio HXCF para não gerar eco em `OnNotify`.
const CONTEXTO_EVENTO_HXCF: GUID = GUID::from_u128(0x4858_4346_0003_4000_8000_0000_0000_0001);

struct GuardaCom {
    desinicializar: bool,
}

impl GuardaCom {
    fn iniciar() -> Result<Self, ErroAudio> {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if hr.is_ok() {
            Ok(Self {
                desinicializar: true,
            })
        } else if hr == RPC_E_CHANGED_MODE {
            Ok(Self {
                desinicializar: false,
            })
        } else {
            Err(ErroAudio::FalhaLeitura(format!(
                "falha ao inicializar COM: {}",
                windows::core::Error::from_hresult(hr)
            )))
        }
    }
}

impl Drop for GuardaCom {
    fn drop(&mut self) {
        if self.desinicializar {
            unsafe { CoUninitialize() };
        }
    }
}

struct SinalMudanca {
    pendente: Mutex<bool>,
    condvar: Condvar,
    precisa_reabrir: AtomicBool,
}

impl SinalMudanca {
    fn novo() -> Arc<Self> {
        Arc::new(Self {
            pendente: Mutex::new(false),
            condvar: Condvar::new(),
            precisa_reabrir: AtomicBool::new(true),
        })
    }

    fn notificar(&self) {
        let mut pendente = self.pendente.lock().unwrap_or_else(PoisonError::into_inner);
        *pendente = true;
        self.condvar.notify_all();
    }

    fn notificar_topologia(&self) {
        self.precisa_reabrir.store(true, Ordering::Release);
        self.notificar();
    }

    fn aguardar(&self, limite: Duration) -> bool {
        let mut pendente = self.pendente.lock().unwrap_or_else(PoisonError::into_inner);
        if *pendente {
            *pendente = false;
            return true;
        }
        let Ok((mut guarda, _)) = self.condvar.wait_timeout_while(pendente, limite, |p| !*p) else {
            return false;
        };
        if *guarda {
            *guarda = false;
            true
        } else {
            false
        }
    }
}

#[implement(IAudioEndpointVolumeCallback)]
struct CallbackVolume {
    sinal: Arc<SinalMudanca>,
}

impl IAudioEndpointVolumeCallback_Impl for CallbackVolume_Impl {
    fn OnNotify(&self, pnotify: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> WinResult<()> {
        if !pnotify.is_null() {
            let dados = unsafe { &*pnotify };
            if dados.guidEventContext == CONTEXTO_EVENTO_HXCF {
                return Ok(());
            }
        }
        self.sinal.notificar();
        Ok(())
    }
}

#[implement(IMMNotificationClient)]
struct ClienteNotificacao {
    sinal: Arc<SinalMudanca>,
}

impl IMMNotificationClient_Impl for ClienteNotificacao_Impl {
    fn OnDeviceStateChanged(
        &self,
        _pwstrdeviceid: &PCWSTR,
        _dwnewstate: DEVICE_STATE,
    ) -> WinResult<()> {
        self.sinal.notificar_topologia();
        Ok(())
    }

    fn OnDeviceAdded(&self, _pwstrdeviceid: &PCWSTR) -> WinResult<()> {
        self.sinal.notificar_topologia();
        Ok(())
    }

    fn OnDeviceRemoved(&self, _pwstrdeviceid: &PCWSTR) -> WinResult<()> {
        self.sinal.notificar_topologia();
        Ok(())
    }

    fn OnDefaultDeviceChanged(
        &self,
        _flow: EDataFlow,
        _role: ERole,
        _pwstrdefaultdeviceid: &PCWSTR,
    ) -> WinResult<()> {
        Ok(())
    }

    fn OnPropertyValueChanged(&self, _pwstrdeviceid: &PCWSTR, _key: &PROPERTYKEY) -> WinResult<()> {
        Ok(())
    }
}

struct EstadoWindows {
    _com: GuardaCom,
    enumerador: IMMDeviceEnumerator,
    cliente_notificacao: IMMNotificationClient,
    callback_volume: IAudioEndpointVolumeCallback,
    endpoint: Option<IAudioEndpointVolume>,
    sinal: Arc<SinalMudanca>,
}

// SAFETY: `EstadoWindows` é inicializado em MTA (`COINIT_MULTITHREADED`) na primeira chamada da
// thread do `MonitorVolume` e usado exclusivamente nela até o `Drop`.
unsafe impl Send for EstadoWindows {}

impl EstadoWindows {
    fn iniciar() -> Result<Self, ErroAudio> {
        let com = GuardaCom::iniciar()?;
        let enumerador: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(|e| {
                ErroAudio::FalhaLeitura(format!("não foi possível abrir o Core Audio: {e}"))
            })?;
        let sinal = SinalMudanca::novo();
        let cliente_notificacao: IMMNotificationClient = ClienteNotificacao {
            sinal: sinal.clone(),
        }
        .into();
        unsafe { enumerador.RegisterEndpointNotificationCallback(&cliente_notificacao) }.map_err(
            |e| ErroAudio::FalhaLeitura(format!("falha ao observar dispositivos de áudio: {e}")),
        )?;
        let callback_volume: IAudioEndpointVolumeCallback = CallbackVolume {
            sinal: sinal.clone(),
        }
        .into();
        Ok(Self {
            _com: com,
            enumerador,
            cliente_notificacao,
            callback_volume,
            endpoint: None,
            sinal,
        })
    }

    fn limpar_endpoint(&mut self) {
        if let Some(ep) = self.endpoint.take() {
            unsafe {
                let _ = ep.UnregisterControlChangeNotify(&self.callback_volume);
            }
        }
    }

    fn garantir_endpoint(&mut self) -> Result<&IAudioEndpointVolume, ErroAudio> {
        if self.sinal.precisa_reabrir.swap(false, Ordering::AcqRel) || self.endpoint.is_none() {
            self.limpar_endpoint();
            self.endpoint = localizar_endpoint(&self.enumerador, &self.callback_volume)?;
        }
        self.endpoint.as_ref().ok_or(ErroAudio::Indisponivel)
    }

    fn ler_atual(&mut self) -> Result<EstadoVolume, ErroAudio> {
        for tentativa in 0..2 {
            let ep = self.garantir_endpoint()?;
            let scalar = unsafe { ep.GetMasterVolumeLevelScalar() };
            let mudo = unsafe { ep.GetMute() };
            match (scalar, mudo) {
                (Ok(v), Ok(m)) => {
                    return Ok(EstadoVolume {
                        nivel: NivelVolume::de_fracao(v),
                        silenciado: m.as_bool(),
                    });
                }
                (Err(e), _) | (_, Err(e)) => {
                    self.limpar_endpoint();
                    self.sinal.precisa_reabrir.store(true, Ordering::Release);
                    if tentativa == 1 {
                        return Err(ErroAudio::FalhaLeitura(e.to_string()));
                    }
                }
            }
        }
        Err(ErroAudio::Indisponivel)
    }

    fn aplicar_estado(&mut self, estado: EstadoVolume) -> Result<(), ErroAudio> {
        self.aplicar_estado_com_contexto(estado, &CONTEXTO_EVENTO_HXCF)
    }

    fn aplicar_estado_com_contexto(
        &mut self,
        estado: EstadoVolume,
        contexto: &GUID,
    ) -> Result<(), ErroAudio> {
        let ep = self.garantir_endpoint()?;
        let resultado = unsafe {
            ep.SetMasterVolumeLevelScalar(estado.nivel.fracao(), contexto)
                .and_then(|()| ep.SetMute(estado.silenciado, contexto))
        };
        if let Err(e) = resultado {
            self.limpar_endpoint();
            self.sinal.precisa_reabrir.store(true, Ordering::Release);
            return Err(ErroAudio::FalhaEscrita(e.to_string()));
        }
        Ok(())
    }
}

impl Drop for EstadoWindows {
    fn drop(&mut self) {
        self.limpar_endpoint();
        unsafe {
            let _ = self
                .enumerador
                .UnregisterEndpointNotificationCallback(&self.cliente_notificacao);
        }
    }
}

unsafe fn eh_cloud_flight(dispositivo: &IMMDevice) -> bool {
    let Ok(topo) = (unsafe { dispositivo.Activate::<IDeviceTopology>(CLSCTX_ALL, None) }) else {
        return false;
    };
    let Ok(conector) = (unsafe { topo.GetConnector(0) }) else {
        return false;
    };
    let Ok(remoto) = (unsafe { conector.GetConnectedTo() }) else {
        return false;
    };
    let Ok(parte) = remoto.cast::<IPart>() else {
        return false;
    };
    let Ok(topo_adaptador) = (unsafe { parte.GetTopologyObject() }) else {
        return false;
    };
    let Ok(pwstr) = (unsafe { topo_adaptador.GetDeviceId() }) else {
        return false;
    };
    let texto = unsafe { pwstr.to_string() }.unwrap_or_default();
    unsafe { CoTaskMemFree(Some(pwstr.as_ptr().cast())) };
    identificador_windows_suportado(&texto)
}

fn localizar_endpoint(
    enumerador: &IMMDeviceEnumerator,
    callback: &IAudioEndpointVolumeCallback,
) -> Result<Option<IAudioEndpointVolume>, ErroAudio> {
    let colecao = unsafe { enumerador.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) }
        .map_err(|e| ErroAudio::FalhaLeitura(format!("falha ao listar saídas de áudio: {e}")))?;
    let total =
        unsafe { colecao.GetCount() }.map_err(|e| ErroAudio::FalhaLeitura(e.to_string()))?;
    for i in 0..total {
        let Ok(dispositivo) = (unsafe { colecao.Item(i) }) else {
            continue;
        };
        if unsafe { eh_cloud_flight(&dispositivo) } {
            let ep: IAudioEndpointVolume = unsafe { dispositivo.Activate(CLSCTX_ALL, None) }
                .map_err(|e| {
                    ErroAudio::FalhaLeitura(format!("falha ao abrir controle de volume: {e}"))
                })?;
            unsafe { ep.RegisterControlChangeNotify(callback) }.map_err(|e| {
                ErroAudio::FalhaLeitura(format!("falha ao observar mudanças de volume: {e}"))
            })?;
            return Ok(Some(ep));
        }
    }
    Ok(None)
}

/// Implementação de `ControleAudio` usando Core Audio do Windows.
pub struct ControleAudioSistema {
    estado: Option<EstadoWindows>,
}

impl ControleAudioSistema {
    /// Verifica que o Core Audio do Windows está acessível; não altera nenhuma configuração (FR-007).
    pub fn novo() -> Result<Self, ErroAudio> {
        let _com = GuardaCom::iniciar()?;
        let _: IMMDeviceEnumerator =
            unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(|e| {
                ErroAudio::FalhaLeitura(format!("não foi possível iniciar o Core Audio: {e}"))
            })?;
        Ok(Self { estado: None })
    }

    fn estado_mut(&mut self) -> Result<&mut EstadoWindows, ErroAudio> {
        if self.estado.is_none() {
            self.estado = Some(EstadoWindows::iniciar()?);
        }
        self.estado.as_mut().ok_or(ErroAudio::Indisponivel)
    }

    /// Aplica o estado sem o GUID do aplicativo para que o `MonitorVolume` receba `OnNotify`
    /// e sincronize a interface após a reversão do scroll.
    pub(crate) fn aplicar_reversao(&mut self, estado: EstadoVolume) -> Result<(), ErroAudio> {
        self.estado_mut()?
            .aplicar_estado_com_contexto(estado, &GUID::zeroed())
    }
}

impl ControleAudio for ControleAudioSistema {
    fn ler(&mut self) -> Result<EstadoVolume, ErroAudio> {
        self.estado_mut()?.ler_atual()
    }

    fn aplicar(&mut self, estado: EstadoVolume) -> Result<(), ErroAudio> {
        self.estado_mut()?.aplicar_estado(estado)
    }

    fn aguardar_mudanca(&mut self, limite: Duration) -> bool {
        let Ok(estado) = self.estado_mut() else {
            std::thread::sleep(limite);
            return false;
        };
        estado.sinal.aguardar(limite)
    }
}
