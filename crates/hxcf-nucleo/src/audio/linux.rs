//! Controle de áudio no Linux via protocolo PulseAudio (`libpulse-binding`), cobrindo
//! PulseAudio e PipeWire (`pipewire-pulse`).

use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use libpulse_binding::callbacks::ListResult;
use libpulse_binding::context::subscribe::{Facility, InterestMaskSet};
use libpulse_binding::context::{Context, FlagSet, State};
use libpulse_binding::mainloop::signal::MainloopSignals;
use libpulse_binding::mainloop::threaded::Mainloop;
use libpulse_binding::operation::{Operation, State as EstadoOperacao};
use libpulse_binding::volume::{ChannelVolumes, Volume};

use super::{ControleAudio, nivel_de_pulse, propriedades_linux_suportadas, pulse_de_nivel};
use crate::volume::{ErroAudio, EstadoVolume};

struct SinalMudanca {
    pendente: Mutex<bool>,
    condvar: Condvar,
}

impl SinalMudanca {
    fn novo() -> Arc<Self> {
        Arc::new(Self {
            pendente: Mutex::new(false),
            condvar: Condvar::new(),
        })
    }

    fn notificar(&self) {
        let mut p = self.pendente.lock().unwrap_or_else(PoisonError::into_inner);
        *p = true;
        self.condvar.notify_all();
    }

    fn aguardar(&self, limite: Duration) -> bool {
        let mut p = self.pendente.lock().unwrap_or_else(PoisonError::into_inner);
        if *p {
            *p = false;
            return true;
        }
        let Ok((mut guarda, _)) = self.condvar.wait_timeout_while(p, limite, |x| !*x) else {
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

#[derive(Clone)]
struct InfoSink {
    indice: u32,
    canais: u8,
    estado: EstadoVolume,
}

struct EstadoLinux {
    mainloop: Rc<RefCell<Mainloop>>,
    contexto: Context,
    sinal: Arc<SinalMudanca>,
}

// SAFETY: `EstadoLinux` é inicializado na primeira chamada da thread do `MonitorVolume` e usado
// exclusivamente nela até o `Drop`.
unsafe impl Send for EstadoLinux {}

impl EstadoLinux {
    fn iniciar() -> Result<Self, ErroAudio> {
        let mainloop = Mainloop::new().ok_or_else(|| {
            ErroAudio::FalhaLeitura("não foi possível criar o laço do PulseAudio".into())
        })?;
        let mainloop = Rc::new(RefCell::new(mainloop));
        let mut contexto = Context::new(mainloop.borrow().deref(), "HXCF").ok_or_else(|| {
            ErroAudio::FalhaLeitura("não foi possível criar o contexto do PulseAudio".into())
        })?;
        let sinal = SinalMudanca::novo();

        let ml_estado = Rc::clone(&mainloop);
        let sinal_estado = sinal.clone();
        contexto.set_state_callback(Some(Box::new(move || {
            sinal_estado.notificar();
            // SAFETY: o callback roda sob o lock interno do mainloop do PulseAudio.
            unsafe { (*ml_estado.as_ptr()).signal(false) };
        })));

        contexto
            .connect(None, FlagSet::NOFLAGS, None)
            .map_err(|e| ErroAudio::FalhaLeitura(format!("falha ao conectar ao áudio: {e}")))?;

        mainloop.borrow_mut().lock();
        if let Err(e) = mainloop.borrow_mut().start() {
            mainloop.borrow_mut().unlock();
            return Err(ErroAudio::FalhaLeitura(format!(
                "falha ao iniciar thread do PulseAudio: {e}"
            )));
        }

        let pronto = loop {
            match contexto.get_state() {
                State::Ready => break Ok(()),
                State::Failed | State::Terminated => break Err(ErroAudio::Indisponivel),
                _ => mainloop.borrow_mut().wait(),
            }
        };
        if let Err(e) = pronto {
            contexto.set_state_callback(None);
            contexto.disconnect();
            mainloop.borrow_mut().unlock();
            mainloop.borrow_mut().stop();
            return Err(e);
        }

        let sinal_eventos = sinal.clone();
        contexto.set_subscribe_callback(Some(Box::new(move |facilidade, _, _| {
            if matches!(facilidade, Some(Facility::Sink)) {
                sinal_eventos.notificar();
            }
        })));
        let ml_sub = Rc::clone(&mainloop);
        let op = contexto.subscribe(InterestMaskSet::SINK, move |_| {
            unsafe { (*ml_sub.as_ptr()).signal(false) };
        });
        esperar_operacao(&mainloop, &op);
        mainloop.borrow_mut().unlock();

        Ok(Self {
            mainloop,
            contexto,
            sinal,
        })
    }

    fn encontrar_sink(&mut self) -> Result<Option<InfoSink>, ErroAudio> {
        self.mainloop.borrow_mut().lock();
        if self.contexto.get_state() != State::Ready {
            self.mainloop.borrow_mut().unlock();
            return Err(ErroAudio::Indisponivel);
        }

        let encontrado: Arc<Mutex<Option<InfoSink>>> = Arc::new(Mutex::new(None));
        let falhou = Arc::new(Mutex::new(false));
        let concluido = Arc::new(Mutex::new(false));

        let enc_cb = encontrado.clone();
        let fal_cb = falhou.clone();
        let con_cb = concluido.clone();
        let ml_cb = Rc::clone(&self.mainloop);

        let op = self
            .contexto
            .introspect()
            .get_sink_info_list(move |item| match item {
                ListResult::Item(sink) => {
                    let vid = sink.proplist.get_str("device.vendor.id");
                    let pid = sink.proplist.get_str("device.product.id");
                    if propriedades_linux_suportadas(vid.as_deref(), pid.as_deref()) {
                        let nivel = nivel_de_pulse(sink.volume.avg().0);
                        let info = InfoSink {
                            indice: sink.index,
                            canais: sink.volume.len(),
                            estado: EstadoVolume {
                                nivel,
                                silenciado: sink.mute,
                            },
                        };
                        *enc_cb.lock().unwrap_or_else(PoisonError::into_inner) = Some(info);
                    }
                }
                ListResult::End => {
                    *con_cb.lock().unwrap_or_else(PoisonError::into_inner) = true;
                    unsafe { (*ml_cb.as_ptr()).signal(false) };
                }
                ListResult::Error => {
                    *fal_cb.lock().unwrap_or_else(PoisonError::into_inner) = true;
                    *con_cb.lock().unwrap_or_else(PoisonError::into_inner) = true;
                    unsafe { (*ml_cb.as_ptr()).signal(false) };
                }
            });

        while !*concluido.lock().unwrap_or_else(PoisonError::into_inner) {
            if matches!(
                op.get_state(),
                EstadoOperacao::Cancelled | EstadoOperacao::Done
            ) {
                break;
            }
            self.mainloop.borrow_mut().wait();
        }
        self.mainloop.borrow_mut().unlock();

        if *falhou.lock().unwrap_or_else(PoisonError::into_inner) {
            return Err(ErroAudio::FalhaLeitura(
                "falha ao consultar saídas de áudio".into(),
            ));
        }
        let info = encontrado
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        Ok(info)
    }

    fn aplicar_estado(&mut self, estado: EstadoVolume) -> Result<(), ErroAudio> {
        let Some(sink) = self.encontrar_sink()? else {
            return Err(ErroAudio::Indisponivel);
        };
        let mut volumes = ChannelVolumes::default();
        let canais = sink.canais.max(1);
        volumes.set(canais, Volume(pulse_de_nivel(estado.nivel)));

        self.mainloop.borrow_mut().lock();
        let ok_vol = Arc::new(Mutex::new(None::<bool>));
        let ok_mudo = Arc::new(Mutex::new(None::<bool>));

        let ov = ok_vol.clone();
        let ml_vol = Rc::clone(&self.mainloop);
        let op_vol = self.contexto.introspect().set_sink_volume_by_index(
            sink.indice,
            &volumes,
            Some(Box::new(move |sucesso| {
                *ov.lock().unwrap_or_else(PoisonError::into_inner) = Some(sucesso);
                unsafe { (*ml_vol.as_ptr()).signal(false) };
            })),
        );
        esperar_operacao(&self.mainloop, &op_vol);

        let om = ok_mudo.clone();
        let ml_mudo = Rc::clone(&self.mainloop);
        let op_mudo = self.contexto.introspect().set_sink_mute_by_index(
            sink.indice,
            estado.silenciado,
            Some(Box::new(move |sucesso| {
                *om.lock().unwrap_or_else(PoisonError::into_inner) = Some(sucesso);
                unsafe { (*ml_mudo.as_ptr()).signal(false) };
            })),
        );
        esperar_operacao(&self.mainloop, &op_mudo);
        self.mainloop.borrow_mut().unlock();

        let vol_ok = ok_vol
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .unwrap_or(false);
        let mudo_ok = ok_mudo
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .unwrap_or(false);
        if !(vol_ok && mudo_ok) {
            return Err(ErroAudio::FalhaEscrita(
                "o servidor de áudio recusou a alteração".into(),
            ));
        }
        Ok(())
    }
}

impl Drop for EstadoLinux {
    fn drop(&mut self) {
        self.mainloop.borrow_mut().lock();
        self.contexto.set_subscribe_callback(None);
        self.contexto.set_state_callback(None);
        self.contexto.disconnect();
        self.mainloop.borrow_mut().unlock();
        self.mainloop.borrow_mut().stop();
    }
}

fn esperar_operacao<G: ?Sized>(mainloop: &Rc<RefCell<Mainloop>>, op: &Operation<G>) {
    while op.get_state() == EstadoOperacao::Running {
        mainloop.borrow_mut().wait();
    }
}

/// Implementação de `ControleAudio` para Linux (PulseAudio e PipeWire).
pub struct ControleAudioSistema {
    estado: Option<EstadoLinux>,
}

impl ControleAudioSistema {
    /// Verifica que o servidor de áudio está acessível; não altera nenhuma configuração (FR-007).
    pub fn novo() -> Result<Self, ErroAudio> {
        let estado = EstadoLinux::iniciar()?;
        drop(estado);
        Ok(Self { estado: None })
    }

    fn estado_mut(&mut self) -> Result<&mut EstadoLinux, ErroAudio> {
        if self.estado.is_none() {
            self.estado = Some(EstadoLinux::iniciar()?);
        }
        self.estado.as_mut().ok_or(ErroAudio::Indisponivel)
    }
}

impl ControleAudio for ControleAudioSistema {
    fn ler(&mut self) -> Result<EstadoVolume, ErroAudio> {
        match self.estado_mut()?.encontrar_sink()? {
            Some(s) => Ok(s.estado),
            None => Err(ErroAudio::Indisponivel),
        }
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
