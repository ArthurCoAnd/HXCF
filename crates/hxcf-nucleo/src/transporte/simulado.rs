//! Transporte simulado para testes: entradas, respostas e falhas programáveis.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use super::{Canal, EntradaHid, Transporte};
use crate::ErroDispositivo;

#[derive(Default)]
struct Interno {
    entradas: Vec<EntradaHid>,
    falhas_abertura: HashMap<String, ErroDispositivo>,
    responde: HashSet<String>,
    /// Bytes 3–4 da resposta à consulta, por caminho (padrão: `0x0F 0x0F`).
    bateria: HashMap<String, [u8; 2]>,
    falha_escrita: HashSet<String>,
    falha_leitura: HashSet<String>,
    filas: HashMap<String, VecDeque<Vec<u8>>>,
    escritas: Vec<(String, Vec<u8>)>,
    aberturas: Vec<String>,
}

type Compartilhado = Arc<Mutex<Interno>>;

fn travar(c: &Compartilhado) -> MutexGuard<'_, Interno> {
    c.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Cria o transporte (entregue ao monitor) e o controle (usado pelo teste).
pub fn transporte_simulado() -> (TransporteSimulado, ControleSimulado) {
    let interno = Compartilhado::default();
    (
        TransporteSimulado(interno.clone()),
        ControleSimulado(interno),
    )
}

pub struct TransporteSimulado(Compartilhado);

#[derive(Clone)]
pub struct ControleSimulado(Compartilhado);

impl ControleSimulado {
    pub fn definir_entradas(&self, entradas: Vec<EntradaHid>) {
        travar(&self.0).entradas = entradas;
    }

    /// `None` libera a abertura.
    pub fn falhar_abertura(&self, caminho: &str, erro: Option<ErroDispositivo>) {
        let mut i = travar(&self.0);
        match erro {
            Some(e) => i.falhas_abertura.insert(caminho.into(), e),
            None => i.falhas_abertura.remove(caminho),
        };
    }

    /// Se o headset responde à consulta de status escrita neste caminho.
    pub fn responder(&self, caminho: &str, responde: bool) {
        let mut i = travar(&self.0);
        if responde {
            i.responde.insert(caminho.into());
        } else {
            i.responde.remove(caminho);
        }
    }

    /// Bytes 3–4 (tensão em mV, big-endian) das próximas respostas à consulta neste caminho.
    pub fn definir_resposta(&self, caminho: &str, bytes_3_e_4: [u8; 2]) {
        travar(&self.0).bateria.insert(caminho.into(), bytes_3_e_4);
    }

    pub fn falhar_escrita(&self, caminho: &str) {
        travar(&self.0).falha_escrita.insert(caminho.into());
    }

    pub fn falhar_leitura(&self, caminho: &str) {
        travar(&self.0).falha_leitura.insert(caminho.into());
    }

    /// Coloca um relatório para ser lido no caminho.
    pub fn enviar(&self, caminho: &str, relatorio: &[u8]) {
        let mut i = travar(&self.0);
        i.filas
            .entry(caminho.into())
            .or_default()
            .push_back(relatorio.to_vec());
    }

    /// Todas as tentativas de escrita, inclusive as que falharam.
    pub fn escritas(&self) -> Vec<(String, Vec<u8>)> {
        travar(&self.0).escritas.clone()
    }

    pub fn aberturas(&self) -> Vec<String> {
        travar(&self.0).aberturas.clone()
    }
}

impl Transporte for TransporteSimulado {
    fn enumerar(&mut self) -> Result<Vec<EntradaHid>, ErroDispositivo> {
        Ok(travar(&self.0).entradas.clone())
    }

    fn abrir(&mut self, caminho: &str) -> Result<Box<dyn Canal>, ErroDispositivo> {
        let mut i = travar(&self.0);
        if let Some(e) = i.falhas_abertura.get(caminho) {
            return Err(e.clone());
        }
        i.aberturas.push(caminho.into());
        Ok(Box::new(CanalSimulado {
            caminho: caminho.into(),
            interno: self.0.clone(),
        }))
    }
}

struct CanalSimulado {
    caminho: String,
    interno: Compartilhado,
}

impl Canal for CanalSimulado {
    fn escrever(&mut self, relatorio: &[u8]) -> Result<(), ErroDispositivo> {
        let mut i = travar(&self.interno);
        i.escritas.push((self.caminho.clone(), relatorio.to_vec()));
        if i.falha_escrita.contains(&self.caminho) {
            return Err(ErroDispositivo::Hid("falha de escrita simulada".into()));
        }
        if i.responde.contains(&self.caminho) {
            let mut resposta = vec![0x0F; 20];
            if let Some(b) = i.bateria.get(&self.caminho) {
                resposta[3..5].copy_from_slice(b);
            }
            i.filas
                .entry(self.caminho.clone())
                .or_default()
                .push_back(resposta);
        }
        Ok(())
    }

    fn ler(&mut self, tempo_limite: Duration) -> Result<Option<Vec<u8>>, ErroDispositivo> {
        {
            let mut i = travar(&self.interno);
            let presente = i.entradas.iter().any(|e| e.caminho == self.caminho);
            if !presente || i.falha_leitura.contains(&self.caminho) {
                return Err(ErroDispositivo::Hid("falha de leitura simulada".into()));
            }
            if let Some(r) = i.filas.get_mut(&self.caminho).and_then(VecDeque::pop_front) {
                return Ok(Some(r));
            }
        }
        thread::sleep(tempo_limite.min(Duration::from_millis(2)));
        Ok(None)
    }
}
