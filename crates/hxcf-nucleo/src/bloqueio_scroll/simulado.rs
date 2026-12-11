//! Implementação simulada de `BloqueadorScroll` para testes sem hardware.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::bloqueio_scroll::BloqueadorScroll;
use crate::scroll::{DisponibilidadeScroll, ErroScroll, EstadoScroll, ModoScroll};

#[derive(Debug)]
struct EstadoInterno {
    disponibilidade: DisponibilidadeScroll,
    erro_ao_aplicar: Option<ErroScroll>,
    desabilitado_atual: bool,
    chamadas: Vec<bool>,
}

/// Bloqueador simulado injetável em `MonitorScroll::iniciar`.
pub struct BloqueadorScrollSimulado {
    interno: Arc<Mutex<EstadoInterno>>,
}

/// Alavanca de controle nos testes para configurar falhas e inspecionar chamadas.
#[derive(Clone)]
pub struct AlavancaScrollSimulado {
    interno: Arc<Mutex<EstadoInterno>>,
}

pub fn bloqueador_scroll_simulado() -> (BloqueadorScrollSimulado, AlavancaScrollSimulado) {
    let interno = Arc::new(Mutex::new(EstadoInterno {
        disponibilidade: DisponibilidadeScroll::Disponivel(ModoScroll::PeloAplicativo),
        erro_ao_aplicar: None,
        desabilitado_atual: false,
        chamadas: Vec::new(),
    }));
    (
        BloqueadorScrollSimulado {
            interno: interno.clone(),
        },
        AlavancaScrollSimulado { interno },
    )
}

impl AlavancaScrollSimulado {
    fn trava(&self) -> MutexGuard<'_, EstadoInterno> {
        self.interno.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn definir_disponibilidade(&self, disponibilidade: DisponibilidadeScroll) {
        self.trava().disponibilidade = disponibilidade;
    }

    pub fn definir_erro_ao_aplicar(&self, erro: Option<ErroScroll>) {
        self.trava().erro_ao_aplicar = erro;
    }

    pub fn chamadas(&self) -> Vec<bool> {
        self.trava().chamadas.clone()
    }

    pub fn ultimo_desabilitado(&self) -> bool {
        self.trava().desabilitado_atual
    }
}

impl BloqueadorScroll for BloqueadorScrollSimulado {
    fn disponibilidade(&self) -> DisponibilidadeScroll {
        self.interno
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .disponibilidade
    }

    fn definir_desabilitado(&mut self, desabilitado: bool) -> Result<EstadoScroll, ErroScroll> {
        let mut g = self.interno.lock().unwrap_or_else(PoisonError::into_inner);
        g.chamadas.push(desabilitado);
        if let Some(erro) = &g.erro_ao_aplicar {
            return Err(erro.clone());
        }
        let modo = match g.disponibilidade {
            DisponibilidadeScroll::Disponivel(m) => m,
            DisponibilidadeScroll::Indisponivel(_) => {
                return Err(ErroScroll::DispositivoNaoEncontrado);
            }
        };
        g.desabilitado_atual = desabilitado;
        Ok(EstadoScroll { desabilitado, modo })
    }
}
