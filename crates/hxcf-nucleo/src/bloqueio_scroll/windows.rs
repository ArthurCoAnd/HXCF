//! Bloqueio alternativo no Windows sem privilégios de administrador (Opção 3):
//! detecta giros da roda do HyperX Cloud Flight via Raw Input (`WM_INPUT`) e reverte
//! imediatamente o volume pelo Core Audio (`ControleAudioSistema`), preservando teclas
//! de volume de outros periféricos e ajustes feitos pelo próprio aplicativo.

use std::ffi::c_void;
use std::mem::size_of;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RID_INPUT, RIDEV_INPUTSINK, RIDI_DEVICENAME, RIM_TYPEHID, RegisterRawInputDevices,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE,
    MSG, PostMessageW, PostQuitMessage, RegisterClassW, TranslateMessage, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_APP, WM_INPUT, WNDCLASSW,
};
use windows::core::w;

use crate::audio::{ControleAudio, ControleAudioSistema, identificador_windows_suportado};
use crate::bloqueio_scroll::BloqueadorScroll;
use crate::scroll::{DisponibilidadeScroll, ErroScroll, EstadoScroll, ModoScroll};
use crate::volume::EstadoVolume;

const WM_APP_SAIR: u32 = WM_APP + 1;
const HID_USAGE_PAGE_CONSUMER: u16 = 0x0C;
const HID_USAGE_CONSUMER_CONTROL: u16 = 0x01;
const JANELA_BLOQUEIO: Duration = Duration::from_millis(250);
const ESPERA_CICLO: Duration = Duration::from_millis(25);
const ATRASO_CONFIRMACAO_RAW_INPUT: Duration = Duration::from_millis(15);

struct BloqueioAtivo {
    parar: Arc<AtomicBool>,
    hwnd_raw: isize,
    thread_raw: Option<JoinHandle<()>>,
    thread_reversor: Option<JoinHandle<()>>,
}

impl BloqueioAtivo {
    fn encerrar(mut self) {
        self.parar.store(true, Ordering::Release);
        if self.hwnd_raw != 0 {
            // SAFETY: `hwnd_raw` pertence à janela de mensagens criada por `thread_raw`.
            unsafe {
                let _ = PostMessageW(
                    Some(HWND(self.hwnd_raw as *mut c_void)),
                    WM_APP_SAIR,
                    WPARAM(0),
                    LPARAM(0),
                );
            }
        }
        if let Some(t) = self.thread_raw.take() {
            let _ = t.join();
        }
        if let Some(t) = self.thread_reversor.take() {
            let _ = t.join();
        }
    }
}

pub struct BloqueadorScrollSistema {
    ativo: Option<BloqueioAtivo>,
}

impl Default for BloqueadorScrollSistema {
    fn default() -> Self {
        Self::novo()
    }
}

impl BloqueadorScrollSistema {
    pub fn novo() -> Self {
        Self { ativo: None }
    }

    fn parar_ativo(&mut self) {
        if let Some(ativo) = self.ativo.take() {
            ativo.encerrar();
        }
    }
}

impl Drop for BloqueadorScrollSistema {
    fn drop(&mut self) {
        self.parar_ativo();
    }
}

impl BloqueadorScroll for BloqueadorScrollSistema {
    fn disponibilidade(&self) -> DisponibilidadeScroll {
        DisponibilidadeScroll::Disponivel(ModoScroll::PeloAplicativo)
    }

    fn definir_desabilitado(&mut self, desabilitado: bool) -> Result<EstadoScroll, ErroScroll> {
        if !desabilitado {
            self.parar_ativo();
            return Ok(EstadoScroll {
                desabilitado: false,
                modo: ModoScroll::PeloAplicativo,
            });
        }
        if self.ativo.is_some() {
            return Ok(EstadoScroll {
                desabilitado: true,
                modo: ModoScroll::PeloAplicativo,
            });
        }

        let mut audio =
            ControleAudioSistema::novo().map_err(|e| ErroScroll::FalhaIo(e.to_string()))?;
        let estado_inicial = audio
            .ler()
            .map_err(|e| ErroScroll::FalhaIo(e.to_string()))?;

        let parar = Arc::new(AtomicBool::new(false));
        let (tx_giro, rx_giro) = mpsc::sync_channel::<()>(1);
        let (tx_hwnd, rx_hwnd) = mpsc::channel::<Result<isize, String>>();

        let parar_raw = parar.clone();
        let thread_raw = thread::spawn(move || {
            executar_raw_input(tx_giro, tx_hwnd, parar_raw);
        });

        let hwnd_raw = match rx_hwnd.recv_timeout(Duration::from_secs(2)) {
            Ok(Ok(h)) => h,
            Ok(Err(msg)) => {
                parar.store(true, Ordering::Release);
                let _ = thread_raw.join();
                return Err(ErroScroll::FalhaIo(msg));
            }
            Err(_) => {
                parar.store(true, Ordering::Release);
                let _ = thread_raw.join();
                return Err(ErroScroll::FalhaIo(
                    "tempo esgotado ao iniciar Raw Input".into(),
                ));
            }
        };

        let parar_rev = parar.clone();
        let thread_reversor = thread::spawn(move || {
            executar_reversor(audio, estado_inicial, rx_giro, parar_rev);
        });

        self.ativo = Some(BloqueioAtivo {
            parar,
            hwnd_raw,
            thread_raw: Some(thread_raw),
            thread_reversor: Some(thread_reversor),
        });

        Ok(EstadoScroll {
            desabilitado: true,
            modo: ModoScroll::PeloAplicativo,
        })
    }
}

fn executar_reversor(
    mut audio: ControleAudioSistema,
    mut estado_alvo: EstadoVolume,
    rx_giro: mpsc::Receiver<()>,
    parar: Arc<AtomicBool>,
) {
    let mut bloqueio_ate: Option<Instant> = None;

    while !parar.load(Ordering::Acquire) {
        if rx_giro.try_recv().is_ok() {
            bloqueio_ate = Some(Instant::now() + JANELA_BLOQUEIO);
        }

        let mudou = audio.aguardar_mudanca(ESPERA_CICLO);
        if parar.load(Ordering::Acquire) {
            break;
        }

        if mudou && bloqueio_ate.is_none() {
            // Aguarda um instante para `WM_INPUT` chegar antes de aceitar a mudança como legítima.
            thread::sleep(ATRASO_CONFIRMACAO_RAW_INPUT);
        }
        while rx_giro.try_recv().is_ok() {
            bloqueio_ate = Some(Instant::now() + JANELA_BLOQUEIO);
        }

        let Ok(atual) = audio.ler() else {
            continue;
        };

        if bloqueio_ate.is_some_and(|ate| Instant::now() < ate) {
            if atual != estado_alvo {
                let _ = audio.aplicar_reversao(estado_alvo);
            }
        } else {
            bloqueio_ate = None;
            if atual != estado_alvo {
                estado_alvo = atual;
            }
        }
    }
}

struct ContextoRaw {
    tx_giro: SyncSender<()>,
}

fn executar_raw_input(
    tx_giro: SyncSender<()>,
    tx_hwnd: mpsc::Sender<Result<isize, String>>,
    parar: Arc<AtomicBool>,
) {
    let classe = w!("HXCF_Scroll_RawInput");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(proc_janela),
        lpszClassName: classe,
        ..Default::default()
    };
    // `RegisterClassW` pode retornar 0 se a classe já existir no processo; `CreateWindowExW` valida.
    unsafe {
        let _ = RegisterClassW(&wc);
    }

    let contexto = Box::new(ContextoRaw { tx_giro });
    let contexto_ptr = Box::into_raw(contexto);

    // SAFETY: `classe` foi registrada acima e `contexto_ptr` vive até o fim desta função.
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            classe,
            w!(""),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            Some(contexto_ptr as *const c_void),
        )
    };
    let Ok(hwnd) = hwnd else {
        // SAFETY: `CreateWindowExW` falhou antes de `WM_NCCREATE`/`WM_CREATE`.
        unsafe {
            drop(Box::from_raw(contexto_ptr));
        }
        let _ = tx_hwnd.send(Err("falha ao criar janela de Raw Input".into()));
        return;
    };

    // SAFETY: `hwnd` válido recém-criado nesta thread.
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
            contexto_ptr as isize,
        );
    }

    let dispositivo = RAWINPUTDEVICE {
        usUsagePage: HID_USAGE_PAGE_CONSUMER,
        usUsage: HID_USAGE_CONSUMER_CONTROL,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: hwnd,
    };
    // SAFETY: ponteiro válido para 1 `RAWINPUTDEVICE`.
    let registrado = unsafe {
        RegisterRawInputDevices(&[dispositivo], size_of::<RAWINPUTDEVICE>() as u32).is_ok()
    };
    if !registrado {
        // SAFETY: libera janela e contexto antes de retornar erro.
        unsafe {
            let _ = DestroyWindow(hwnd);
            drop(Box::from_raw(contexto_ptr));
        }
        let _ = tx_hwnd.send(Err("falha ao registrar Raw Input".into()));
        return;
    }

    let _ = tx_hwnd.send(Ok(hwnd.0 as isize));

    let mut msg = MSG::default();
    // SAFETY: laço padrão de mensagens da thread dona de `hwnd`.
    unsafe {
        while !parar.load(Ordering::Acquire) && GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let _ = DestroyWindow(hwnd);
        drop(Box::from_raw(contexto_ptr));
    }
}

unsafe extern "system" fn proc_janela(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_INPUT => {
            // SAFETY: `GWLP_USERDATA` guarda `ContextoRaw` enquanto `hwnd` existe.
            let ptr = unsafe {
                windows::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
                    hwnd,
                    windows::Win32::UI::WindowsAndMessaging::GWLP_USERDATA,
                )
            } as *const ContextoRaw;
            if !ptr.is_null() {
                let ctx = unsafe { &*ptr };
                if eh_giro_cloud_flight(HRAWINPUT(lparam.0 as *mut c_void)) {
                    let _ = ctx.tx_giro.try_send(());
                }
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_APP_SAIR => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn eh_giro_cloud_flight(hrawinput: HRAWINPUT) -> bool {
    let mut tamanho: u32 = 0;
    // SAFETY: consulta tamanho necessário do buffer.
    let rc = unsafe {
        GetRawInputData(
            hrawinput,
            RID_INPUT,
            None,
            &mut tamanho,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if rc != 0 || tamanho == 0 {
        return false;
    }

    let mut buf = vec![0u8; tamanho as usize];
    // SAFETY: `buf` tem exatamente `tamanho` bytes.
    let lidos = unsafe {
        GetRawInputData(
            hrawinput,
            RID_INPUT,
            Some(buf.as_mut_ptr() as *mut c_void),
            &mut tamanho,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if lidos == u32::MAX || (lidos as usize) < size_of::<RAWINPUTHEADER>() {
        return false;
    }

    // SAFETY: `buf` tem ao menos `RAWINPUTHEADER` bytes e foi preenchido por `GetRawInputData`.
    let raw = unsafe { &*(buf.as_ptr() as *const RAWINPUT) };
    if raw.header.dwType != RIM_TYPEHID.0 {
        return false;
    }

    let mut len_nome: u32 = 0;
    // SAFETY: consulta o tamanho do nome do dispositivo em caracteres UTF-16.
    let rc_nome = unsafe {
        GetRawInputDeviceInfoW(
            Some(raw.header.hDevice),
            RIDI_DEVICENAME,
            None,
            &mut len_nome,
        )
    };
    if rc_nome != 0 || len_nome == 0 {
        return false;
    }

    let mut nome_utf16 = vec![0u16; len_nome as usize];
    // SAFETY: `nome_utf16` tem `len_nome` elementos.
    let lido_nome = unsafe {
        GetRawInputDeviceInfoW(
            Some(raw.header.hDevice),
            RIDI_DEVICENAME,
            Some(nome_utf16.as_mut_ptr() as *mut c_void),
            &mut len_nome,
        )
    };
    if lido_nome == u32::MAX {
        return false;
    }

    let fim = nome_utf16
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(nome_utf16.len());
    let nome = String::from_utf16_lossy(&nome_utf16[..fim]);
    identificador_windows_suportado(&nome)
}
