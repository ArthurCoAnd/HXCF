//! Thread que acompanha o receptor e emite `EventoConexao` quando algo muda.

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::bateria::FiltroExibicao;
use crate::constantes::{PAGINA_USO_EVENTOS, PAGINAS_USO_STATUS, USO_STATUS};
use crate::protocolo::{CONSULTA_STATUS, LeituraStatus, Relatorio, interpretar};
use crate::transporte::{Canal, EntradaHid, Transporte};
use crate::{
    Dispositivo, DispositivoId, ErroDispositivo, EstadoConexao, EventoConexao, Modelo, Retrato,
};

/// Espera por relatório em cada canal a cada volta do laço.
const TEMPO_LEITURA: Duration = Duration::from_millis(50);
/// Pausa do laço quando não há receptor aberto.
const PAUSA_OCIOSA: Duration = Duration::from_millis(20);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigMonitor {
    pub intervalo_varredura: Duration,
    pub tempo_limite_consulta: Duration,
    /// Consulta de status periódica enquanto `Conectado` (exceção de FR-008).
    /// `None` até a verificação em hardware mostrar que é necessária (research R5 da 001).
    /// O aplicativo usa `Some(5 s)` para ler a bateria (FR-002 da 002).
    pub intervalo_consulta_periodica: Option<Duration>,
    /// Mostra "Carga completa" para o padrão "100%, sem carregar" (FR-003, experimental).
    pub carga_completa_experimental: bool,
}

impl Default for ConfigMonitor {
    fn default() -> Self {
        Self {
            intervalo_varredura: Duration::from_secs(1),
            tempo_limite_consulta: Duration::from_secs(1),
            intervalo_consulta_periodica: None,
            carga_completa_experimental: false,
        }
    }
}

pub struct Monitor {
    eventos: Receiver<EventoConexao>,
    parar: Sender<()>,
    thread: Option<JoinHandle<()>>,
}

impl Monitor {
    /// Enumera imediatamente e emite o primeiro `Estado` em até 2 s (SC-001); depois, só mudanças.
    pub fn iniciar<T: Transporte>(transporte: T, config: ConfigMonitor) -> Monitor {
        let (tx_eventos, eventos) = mpsc::channel();
        let (parar, rx_parar) = mpsc::channel();
        let thread = thread::spawn(move || {
            Laco {
                transporte,
                config,
                eventos: tx_eventos,
                ativo: None,
                bloqueado: None,
                com_falha: Vec::new(),
                receptores: 0,
                ultimo: None,
            }
            .executar(&rx_parar)
        });
        Monitor {
            eventos,
            parar,
            thread: Some(thread),
        }
    }

    pub fn eventos(&self) -> &Receiver<EventoConexao> {
        &self.eventos
    }

    /// Para a thread e fecha os dispositivos.
    pub fn parar(mut self) {
        let _ = self.parar.send(());
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Agrupa as coleções enumeradas em receptores físicos (research R4).
fn agrupar(entradas: &[EntradaHid]) -> Vec<Dispositivo> {
    let suportadas: Vec<(&EntradaHid, Modelo)> = entradas
        .iter()
        .filter_map(|e| Modelo::de_ids(e.vid, e.pid).map(|m| (e, m)))
        .collect();
    let status: Vec<_> = suportadas
        .iter()
        .filter(|(e, _)| PAGINAS_USO_STATUS.contains(&e.pagina_uso) && e.uso == USO_STATUS)
        .collect();
    status
        .iter()
        .map(|(s, modelo)| {
            // shortcut: sem número de série e com mais de um receptor, os eventos não são
            // associados (só a consulta funciona); melhorar se aparecer em hardware.
            let eventos = suportadas.iter().find(|(e, _)| {
                e.pagina_uso == PAGINA_USO_EVENTOS
                    && match (&s.numero_serie, &e.numero_serie) {
                        (Some(a), Some(b)) => a == b,
                        _ => status.len() == 1,
                    }
            });
            Dispositivo {
                id: DispositivoId(s.caminho.clone()),
                modelo: *modelo,
                caminho_status: s.caminho.clone(),
                caminho_eventos: eventos
                    .map(|(e, _)| e.caminho.clone())
                    .filter(|c| *c != s.caminho),
            }
        })
        .collect()
}

struct Ativo {
    dispositivo: Dispositivo,
    status: Box<dyn Canal>,
    eventos: Option<Box<dyn Canal>>,
    ligado: bool,
    ultima_consulta: Instant,
    /// Bateria exibida desta conexão; reiniciado sempre que o headset deixa de responder.
    filtro: FiltroExibicao,
}

impl Ativo {
    /// Toda resposta de status passa por aqui (research R6).
    fn registrar_leitura(&mut self, leitura: LeituraStatus) {
        self.ligado = true;
        self.filtro.registrar(leitura);
    }

    fn desligar(&mut self) {
        self.ligado = false;
        self.filtro.reiniciar();
    }
}

enum Consulta {
    Respondeu(LeituraStatus),
    SemResposta,
    FalhaEscrita(ErroDispositivo),
    FalhaLeitura(ErroDispositivo),
}

/// Envia uma única `CONSULTA_STATUS` e espera a resposta; nunca repete (FR-008).
fn consultar(ativo: &mut Ativo, tempo_limite: Duration) -> Consulta {
    ativo.ultima_consulta = Instant::now();
    if let Err(e) = ativo.status.escrever(&CONSULTA_STATUS) {
        return Consulta::FalhaEscrita(e);
    }
    let limite = Instant::now() + tempo_limite;
    loop {
        let agora = Instant::now();
        if agora >= limite {
            return Consulta::SemResposta;
        }
        match ativo.status.ler(limite - agora) {
            Ok(Some(b)) => {
                if let Some(Relatorio::RespostaStatus(leitura)) = interpretar(&b) {
                    return Consulta::Respondeu(leitura);
                }
            }
            Ok(None) => {}
            Err(e) => return Consulta::FalhaLeitura(e),
        }
    }
}

struct Laco<T> {
    transporte: T,
    config: ConfigMonitor,
    eventos: Sender<EventoConexao>,
    ativo: Option<Ativo>,
    /// Estado `SemPermissao`/`Ocupado` do primeiro candidato que não abriu.
    bloqueado: Option<EstadoConexao>,
    /// Receptores que falharam em I/O; ignorados até sumirem da enumeração (sem escrita em loop).
    com_falha: Vec<DispositivoId>,
    receptores: usize,
    ultimo: Option<Retrato>,
}

impl<T: Transporte> Laco<T> {
    fn executar(mut self, parar: &Receiver<()>) {
        let mut proxima_varredura = Instant::now();
        loop {
            if Instant::now() >= proxima_varredura {
                self.varrer();
                proxima_varredura = Instant::now() + self.config.intervalo_varredura;
            }
            let pausa = if self.ativo.is_some() {
                self.ler_eventos();
                self.consulta_periodica();
                Duration::ZERO
            } else {
                PAUSA_OCIOSA
            };
            if !self.emitir_retrato() {
                return;
            }
            match parar.recv_timeout(pausa) {
                Err(RecvTimeoutError::Timeout) => {}
                _ => return,
            }
        }
    }

    fn aviso(&self, erro: ErroDispositivo) {
        let _ = self.eventos.send(EventoConexao::Aviso(erro));
    }

    fn varrer(&mut self) {
        let dispositivos = match self.transporte.enumerar() {
            Ok(e) => agrupar(&e),
            Err(e) => return self.aviso(e),
        };
        self.com_falha
            .retain(|id| dispositivos.iter().any(|d| &d.id == id));
        self.receptores = dispositivos.len();
        if let Some(a) = &self.ativo {
            if dispositivos.iter().any(|d| d.id == a.dispositivo.id) {
                return;
            }
            self.ativo = None;
            self.aviso(ErroDispositivo::Desconectado);
        }
        self.escolher(dispositivos);
    }

    /// Escolhe o receptor ativo (research R14): o primeiro cujo headset responde; senão, o
    /// primeiro que abrir; sem permissão/ocupado só se nenhum abrir.
    fn escolher(&mut self, dispositivos: Vec<Dispositivo>) {
        self.bloqueado = None;
        let mut reserva = None;
        for d in dispositivos {
            if self.com_falha.contains(&d.id) {
                continue;
            }
            match self.abrir(&d) {
                Ok(mut ativo) => match consultar(&mut ativo, self.config.tempo_limite_consulta) {
                    Consulta::Respondeu(leitura) => {
                        ativo.registrar_leitura(leitura);
                        self.ativo = Some(ativo);
                        return;
                    }
                    Consulta::SemResposta => {
                        reserva.get_or_insert(ativo);
                    }
                    Consulta::FalhaEscrita(e) => {
                        self.aviso(e);
                        reserva.get_or_insert(ativo);
                    }
                    Consulta::FalhaLeitura(e) => {
                        self.aviso(e);
                        self.com_falha.push(d.id);
                    }
                },
                Err(ErroDispositivo::PermissaoNegada { .. }) => {
                    self.bloqueado.get_or_insert(EstadoConexao::SemPermissao(d));
                }
                Err(ErroDispositivo::Ocupado { .. }) => {
                    self.bloqueado.get_or_insert(EstadoConexao::Ocupado(d));
                }
                Err(e) => {
                    self.aviso(e);
                    self.com_falha.push(d.id);
                }
            }
        }
        self.ativo = reserva;
    }

    fn abrir(&mut self, d: &Dispositivo) -> Result<Ativo, ErroDispositivo> {
        let status = self.transporte.abrir(&d.caminho_status)?;
        let eventos = match &d.caminho_eventos {
            Some(c) => Some(self.transporte.abrir(c)?),
            None => None,
        };
        Ok(Ativo {
            dispositivo: d.clone(),
            status,
            eventos,
            ligado: false,
            ultima_consulta: Instant::now(),
            filtro: FiltroExibicao::novo(self.config.carga_completa_experimental),
        })
    }

    fn ler_eventos(&mut self) {
        let Some(a) = self.ativo.as_mut() else {
            return;
        };
        let mut relatorios = Vec::new();
        let mut erro = None;
        for canal in [Some(&mut a.status), a.eventos.as_mut()]
            .into_iter()
            .flatten()
        {
            match canal.ler(TEMPO_LEITURA) {
                Ok(Some(b)) => relatorios.extend(interpretar(&b)),
                Ok(None) => {}
                Err(e) => {
                    erro = Some(e);
                    break;
                }
            }
        }
        if let Some(e) = erro {
            return self.falha_leitura(e);
        }
        for relatorio in relatorios {
            let Some(a) = self.ativo.as_mut() else {
                return;
            };
            match relatorio {
                Relatorio::Desligado => a.desligar(),
                Relatorio::RespostaStatus(leitura) => a.registrar_leitura(leitura),
                // Confirma com uma única consulta (research R5).
                Relatorio::Ligado => {
                    let resultado = consultar(a, self.config.tempo_limite_consulta);
                    self.aplicar_consulta(resultado);
                }
            }
        }
    }

    fn consulta_periodica(&mut self) {
        let Some(intervalo) = self.config.intervalo_consulta_periodica else {
            return;
        };
        let Some(a) = self.ativo.as_mut() else {
            return;
        };
        if a.ligado && a.ultima_consulta.elapsed() >= intervalo {
            let resultado = consultar(a, self.config.tempo_limite_consulta);
            self.aplicar_consulta(resultado);
        }
    }

    /// Atualiza `ligado` e a bateria com o resultado; devolve `true` se o receptor ativo foi
    /// descartado.
    fn aplicar_consulta(&mut self, resultado: Consulta) -> bool {
        let leitura = match resultado {
            Consulta::Respondeu(leitura) => Some(leitura),
            Consulta::SemResposta => None,
            Consulta::FalhaEscrita(e) => {
                self.aviso(e);
                None
            }
            Consulta::FalhaLeitura(e) => {
                self.falha_leitura(e);
                return true;
            }
        };
        if let Some(a) = self.ativo.as_mut() {
            match leitura {
                Some(l) => a.registrar_leitura(l),
                None => a.desligar(),
            }
        }
        false
    }

    /// Falha de I/O no receptor ativo: removido (Desconectado) ou com defeito (ignorado até
    /// ser reconectado). Em seguida escolhe outro receptor, se houver.
    fn falha_leitura(&mut self, erro: ErroDispositivo) {
        let Some(a) = self.ativo.take() else {
            return;
        };
        let presente = self
            .transporte
            .enumerar()
            .map(|e| agrupar(&e).iter().any(|d| d.id == a.dispositivo.id))
            .unwrap_or(false);
        if presente {
            self.com_falha.push(a.dispositivo.id);
            self.aviso(erro);
        } else {
            self.aviso(ErroDispositivo::Desconectado);
        }
        self.varrer();
    }

    fn retrato(&self) -> Retrato {
        // A bateria só existe no ramo `Conectado` (FR-006).
        let (estado, bateria) = match (&self.ativo, &self.bloqueado) {
            (Some(a), _) if a.ligado => (
                EstadoConexao::Conectado(a.dispositivo.clone()),
                a.filtro.exibido(),
            ),
            (Some(a), _) => (EstadoConexao::HeadsetDesligado(a.dispositivo.clone()), None),
            (None, Some(b)) => (b.clone(), None),
            (None, None) => (EstadoConexao::NaoEncontrado, None),
        };
        Retrato {
            estado,
            receptores_extras: self.receptores.saturating_sub(1),
            bateria,
        }
    }

    /// Emite o retrato se mudou; devolve `false` se ninguém mais escuta.
    fn emitir_retrato(&mut self) -> bool {
        let atual = self.retrato();
        if self.ultimo.as_ref() == Some(&atual) {
            return true;
        }
        self.ultimo = Some(atual.clone());
        self.eventos.send(EventoConexao::Estado(atual)).is_ok()
    }
}
