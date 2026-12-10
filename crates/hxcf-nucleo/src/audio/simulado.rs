//! Controle de áudio simulado para testes sem hardware nem servidor de áudio.

use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use super::ControleAudio;
use crate::volume::{ErroAudio, EstadoVolume};

struct Interno {
    estado: Result<EstadoVolume, ErroAudio>,
    erro_escrita: Option<ErroAudio>,
    escritas: Vec<EstadoVolume>,
    mudou: bool,
}

#[derive(Clone)]
struct Compartilhado {
    estado: Arc<Mutex<Interno>>,
    sinal: Arc<Condvar>,
}

fn travar(c: &Arc<Mutex<Interno>>) -> MutexGuard<'_, Interno> {
    c.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn controle_audio_simulado(
    inicial: Result<EstadoVolume, ErroAudio>,
) -> (ControleAudioSimulado, AlavancaAudioSimulado) {
    let compartilhado = Compartilhado {
        estado: Arc::new(Mutex::new(Interno {
            estado: inicial,
            erro_escrita: None,
            escritas: Vec::new(),
            mudou: false,
        })),
        sinal: Arc::new(Condvar::new()),
    };
    (
        ControleAudioSimulado(compartilhado.clone()),
        AlavancaAudioSimulado(compartilhado),
    )
}

pub struct ControleAudioSimulado(Compartilhado);

#[derive(Clone)]
pub struct AlavancaAudioSimulado(Compartilhado);

impl AlavancaAudioSimulado {
    /// Altera o estado externo (ex.: roda física ou mixer do SO) e acorda `aguardar_mudanca`.
    pub fn definir_externo(&self, estado: Result<EstadoVolume, ErroAudio>) {
        let mut i = travar(&self.0.estado);
        i.estado = estado;
        i.mudou = true;
        self.0.sinal.notify_all();
    }

    /// Programa o erro da próxima (ou todas, se mantido) chamada a `aplicar()`.
    pub fn programar_erro_escrita(&self, erro: Option<ErroAudio>) {
        travar(&self.0.estado).erro_escrita = erro;
    }

    /// Todas as tentativas de escrita recebidas por `aplicar()`, inclusive as que falharam.
    pub fn escritas(&self) -> Vec<EstadoVolume> {
        travar(&self.0.estado).escritas.clone()
    }
}

impl ControleAudio for ControleAudioSimulado {
    fn ler(&mut self) -> Result<EstadoVolume, ErroAudio> {
        travar(&self.0.estado).estado.clone()
    }

    fn aplicar(&mut self, estado: EstadoVolume) -> Result<(), ErroAudio> {
        let mut i = travar(&self.0.estado);
        i.escritas.push(estado);
        if let Some(erro) = i.erro_escrita.clone() {
            return Err(erro);
        }
        if let Err(erro) = &i.estado {
            return Err(erro.clone());
        }
        i.estado = Ok(estado);
        Ok(())
    }

    fn aguardar_mudanca(&mut self, limite: Duration) -> bool {
        let mut i = travar(&self.0.estado);
        if i.mudou {
            i.mudou = false;
            return true;
        }
        let Ok((mut guarda, _)) = self.0.sinal.wait_timeout_while(i, limite, |x| !x.mudou) else {
            return false;
        };
        if guarda.mudou {
            guarda.mudou = false;
            true
        } else {
            false
        }
    }
}
