//! Tipos de domínio, controlador de arraste e monitor de volume (feature 003).

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::audio::ControleAudio;

/// Intervalo de espera entre verificações de comando enquanto conectado.
const ESPERA_COMANDO_AUDIO: Duration = Duration::from_millis(25);

/// Porcentagem de volume de saída do headset, sempre entre 0 e 100 (FR-001, FR-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NivelVolume(u8);

impl NivelVolume {
    pub const MINIMO: Self = Self(0);
    pub const MAXIMO: Self = Self(100);

    pub fn novo(valor: u8) -> Option<Self> {
        (valor <= 100).then_some(Self(valor))
    }

    pub fn limitar(valor: u8) -> Self {
        Self(valor.min(100))
    }

    pub fn de_fracao(fracao: f32) -> Self {
        if !fracao.is_finite() {
            return Self::MINIMO;
        }
        Self((fracao.clamp(0.0, 1.0) * 100.0).round() as u8)
    }

    pub fn valor(self) -> u8 {
        self.0
    }

    pub fn fracao(self) -> f32 {
        f32::from(self.0) / 100.0
    }

    pub fn ajustar(self, delta: i8) -> Self {
        let novo = i16::from(self.0) + i16::from(delta);
        Self(novo.clamp(0, 100) as u8)
    }
}

/// Estado de volume sincronizado com o mixer nativo do sistema operacional (FR-001, FR-003, FR-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoVolume {
    pub nivel: NivelVolume,
    pub silenciado: bool,
}

impl EstadoVolume {
    /// FR-003: mover para > 0% enquanto silenciado reativa automaticamente;
    /// ajustar para 0% não ativa o mudo automaticamente.
    pub fn aplicar_nivel(self, nivel: NivelVolume) -> Self {
        let silenciado = if self.silenciado && nivel.valor() > 0 {
            false
        } else {
            self.silenciado
        };
        Self { nivel, silenciado }
    }

    /// FR-003: alterna mudo preservando `nivel`.
    pub fn alternar_silenciado(self) -> Self {
        Self {
            nivel: self.nivel,
            silenciado: !self.silenciado,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroAudio {
    #[error("saída de áudio do HyperX Cloud Flight indisponível")]
    Indisponivel,
    #[error("falha ao ler o volume do headset: {0}")]
    FalhaLeitura(String),
    #[error("falha ao aplicar o volume do headset: {0}")]
    FalhaEscrita(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoAudio {
    Atualizado(EstadoVolume),
    Indisponivel,
    Desabilitado,
    Erro(ErroAudio),
}

/// Limitador puro de frequência para arraste do slider sem fila de valores intermediários (FR-002).
#[derive(Debug, Clone)]
pub struct ControladorArraste {
    intervalo: Duration,
    ultimo_enviado: Option<(NivelVolume, Instant)>,
    pendente: Option<NivelVolume>,
}

impl ControladorArraste {
    pub const INTERVALO_PADRAO: Duration = Duration::from_millis(50);

    pub fn novo(intervalo: Duration) -> Self {
        Self {
            intervalo,
            ultimo_enviado: None,
            pendente: None,
        }
    }

    pub fn ao_arrastar(&mut self, nivel: NivelVolume, agora: Instant) -> Option<NivelVolume> {
        let pronto = match self.ultimo_enviado {
            Some((ultimo, _)) if ultimo == nivel && self.pendente.is_none() => return None,
            Some((_, instante)) => agora.saturating_duration_since(instante) >= self.intervalo,
            None => true,
        };
        if pronto {
            self.ultimo_enviado = Some((nivel, agora));
            self.pendente = None;
            Some(nivel)
        } else {
            self.pendente = Some(nivel);
            None
        }
    }

    pub fn ao_soltar(&mut self, agora: Instant) -> Option<NivelVolume> {
        let pendente = self.pendente.take()?;
        if self.ultimo_enviado.is_some_and(|(u, _)| u == pendente) {
            return None;
        }
        self.ultimo_enviado = Some((pendente, agora));
        Some(pendente)
    }

    pub fn cancelar(&mut self) {
        self.pendente = None;
        self.ultimo_enviado = None;
    }
}

impl Default for ControladorArraste {
    fn default() -> Self {
        Self::novo(Self::INTERVALO_PADRAO)
    }
}

enum ComandoAudio {
    Conexao(bool),
    DefinirNivel(NivelVolume),
    DefinirSilenciado(bool),
    Parar,
}

/// Thread que acompanha o endpoint de áudio do HyperX Cloud Flight e aplica ações do usuário.
pub struct MonitorVolume {
    eventos: Receiver<EventoAudio>,
    comandos: Sender<ComandoAudio>,
    thread: Option<JoinHandle<()>>,
}

impl MonitorVolume {
    /// Inicia no estado `Desabilitado` (até a feature 001 confirmar `Conectado`).
    /// Nunca envia escritas de volume ao iniciar (FR-007).
    pub fn iniciar<C: ControleAudio>(controle: C) -> Self {
        let (tx_eventos, eventos) = mpsc::channel();
        let (comandos, rx_comandos) = mpsc::channel();
        let thread = thread::spawn(move || {
            LacoAudio {
                controle,
                eventos: tx_eventos,
                conectado: false,
                ultimo_estado: None,
                indisponivel: false,
            }
            .executar(&rx_comandos)
        });
        Self {
            eventos,
            comandos,
            thread: Some(thread),
        }
    }

    pub fn eventos(&self) -> &Receiver<EventoAudio> {
        &self.eventos
    }

    pub fn controle(&self) -> ControleMonitorVolume {
        ControleMonitorVolume(self.comandos.clone())
    }

    pub fn atualizar_conexao(&self, conectado: bool) {
        let _ = self.comandos.send(ComandoAudio::Conexao(conectado));
    }

    pub fn definir_nivel(&self, nivel: NivelVolume) {
        let _ = self.comandos.send(ComandoAudio::DefinirNivel(nivel));
    }

    pub fn definir_silenciado(&self, silenciado: bool) {
        let _ = self
            .comandos
            .send(ComandoAudio::DefinirSilenciado(silenciado));
    }

    pub fn parar(mut self) {
        let _ = self.comandos.send(ComandoAudio::Parar);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Alavanca clonável para enviar comandos ao `MonitorVolume` a partir de outras threads.
#[derive(Clone)]
pub struct ControleMonitorVolume(Sender<ComandoAudio>);

impl ControleMonitorVolume {
    pub fn atualizar_conexao(&self, conectado: bool) {
        let _ = self.0.send(ComandoAudio::Conexao(conectado));
    }

    pub fn definir_nivel(&self, nivel: NivelVolume) {
        let _ = self.0.send(ComandoAudio::DefinirNivel(nivel));
    }

    pub fn definir_silenciado(&self, silenciado: bool) {
        let _ = self.0.send(ComandoAudio::DefinirSilenciado(silenciado));
    }
}

struct LacoAudio<C> {
    controle: C,
    eventos: Sender<EventoAudio>,
    conectado: bool,
    ultimo_estado: Option<EstadoVolume>,
    indisponivel: bool,
}

impl<C: ControleAudio> LacoAudio<C> {
    fn executar(mut self, comandos: &Receiver<ComandoAudio>) {
        if !self.emitir(EventoAudio::Desabilitado) {
            return;
        }
        loop {
            if !self.conectado {
                match comandos.recv() {
                    Ok(cmd) => {
                        if !self.processar_lote(Some(cmd), comandos) {
                            return;
                        }
                    }
                    Err(_) => return,
                }
                continue;
            }

            if self.controle.aguardar_mudanca(ESPERA_COMANDO_AUDIO) && !self.ler_e_emitir() {
                return;
            }

            match comandos.try_recv() {
                Ok(cmd) => {
                    if !self.processar_lote(Some(cmd), comandos) {
                        return;
                    }
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => return,
            }
        }
    }

    /// Drena todos os comandos pendentes na fila, mantendo apenas o estado mais recente (sem fila).
    fn processar_lote(
        &mut self,
        primeiro: Option<ComandoAudio>,
        comandos: &Receiver<ComandoAudio>,
    ) -> bool {
        let mut pendente: Option<EstadoVolume> = None;
        let mut iter = primeiro.into_iter().chain(comandos.try_iter());
        for cmd in &mut iter {
            match cmd {
                ComandoAudio::Parar => return false,
                ComandoAudio::Conexao(c) => {
                    if c != self.conectado {
                        self.conectado = c;
                        pendente = None;
                        if c {
                            self.ultimo_estado = None;
                            self.indisponivel = false;
                            if !self.ler_e_emitir() {
                                return false;
                            }
                        } else {
                            self.ultimo_estado = None;
                            self.indisponivel = false;
                            if !self.emitir(EventoAudio::Desabilitado) {
                                return false;
                            }
                        }
                    }
                }
                ComandoAudio::DefinirNivel(n) => {
                    if self.conectado
                        && let Some(base) = pendente.or(self.ultimo_estado)
                    {
                        pendente = Some(base.aplicar_nivel(n));
                    }
                }
                ComandoAudio::DefinirSilenciado(m) => {
                    if self.conectado
                        && let Some(base) = pendente.or(self.ultimo_estado)
                    {
                        pendente = Some(EstadoVolume {
                            silenciado: m,
                            ..base
                        });
                    }
                }
            }
        }
        if let Some(alvo) = pendente
            && self.conectado
            && let Some(atual) = self.ultimo_estado
            && alvo != atual
            && !self.aplicar_e_emitir(alvo, atual)
        {
            return false;
        }
        true
    }

    fn ler_e_emitir(&mut self) -> bool {
        match self.controle.ler() {
            Ok(estado) => {
                self.indisponivel = false;
                if self.ultimo_estado != Some(estado) {
                    self.ultimo_estado = Some(estado);
                    return self.emitir(EventoAudio::Atualizado(estado));
                }
                true
            }
            Err(ErroAudio::Indisponivel) => {
                self.ultimo_estado = None;
                if !self.indisponivel {
                    self.indisponivel = true;
                    return self.emitir(EventoAudio::Indisponivel);
                }
                true
            }
            Err(e) => self.emitir(EventoAudio::Erro(e)),
        }
    }

    fn aplicar_e_emitir(&mut self, alvo: EstadoVolume, anterior: EstadoVolume) -> bool {
        match self.controle.aplicar(alvo) {
            Ok(()) => {
                self.indisponivel = false;
                self.ultimo_estado = Some(alvo);
                self.emitir(EventoAudio::Atualizado(alvo))
            }
            Err(ErroAudio::Indisponivel) => {
                self.ultimo_estado = None;
                self.indisponivel = true;
                self.emitir(EventoAudio::Indisponivel)
            }
            Err(e) => {
                // Reverte explicitamente a UI ao último estado conhecido sem repetir a escrita (FR-008).
                self.emitir(EventoAudio::Erro(e)) && self.emitir(EventoAudio::Atualizado(anterior))
            }
        }
    }

    fn emitir(&self, evento: EventoAudio) -> bool {
        self.eventos.send(evento).is_ok()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nivel_volume_valida_limita_e_ajusta_com_saturacao() {
        assert_eq!(NivelVolume::novo(0), Some(NivelVolume::MINIMO));
        assert_eq!(NivelVolume::novo(100), Some(NivelVolume::MAXIMO));
        assert_eq!(NivelVolume::novo(101), None);
        assert_eq!(NivelVolume::novo(255), None);

        assert_eq!(NivelVolume::limitar(101), NivelVolume::MAXIMO);
        assert_eq!(NivelVolume::limitar(42).valor(), 42);

        assert_eq!(NivelVolume::de_fracao(-0.5), NivelVolume::MINIMO);
        assert_eq!(NivelVolume::de_fracao(0.354).valor(), 35);
        assert_eq!(NivelVolume::de_fracao(0.356).valor(), 36);
        assert_eq!(NivelVolume::de_fracao(1.5), NivelVolume::MAXIMO);
        assert_eq!(NivelVolume::de_fracao(f32::NAN), NivelVolume::MINIMO);

        assert_eq!(NivelVolume::MINIMO.ajustar(-1), NivelVolume::MINIMO);
        assert_eq!(NivelVolume::MAXIMO.ajustar(1), NivelVolume::MAXIMO);
        assert_eq!(NivelVolume::limitar(50).ajustar(10).valor(), 60);
        assert_eq!(NivelVolume::limitar(5).ajustar(-10), NivelVolume::MINIMO);
        assert_eq!(NivelVolume::limitar(95).ajustar(10), NivelVolume::MAXIMO);
        assert!((NivelVolume::limitar(25).fracao() - 0.25).abs() < f32::EPSILON);
    }

    #[test]
    fn controlador_arraste_limita_frequencia_e_descarta_intermediarios() {
        let mut c = ControladorArraste::default();
        let t0 = std::time::Instant::now();
        let t10 = t0 + std::time::Duration::from_millis(10);
        let t20 = t0 + std::time::Duration::from_millis(20);
        let t50 = t0 + std::time::Duration::from_millis(50);

        // Primeiro movimento é enviado imediatamente.
        assert_eq!(
            c.ao_arrastar(NivelVolume::limitar(50), t0),
            Some(NivelVolume::limitar(50))
        );
        // Movimentos dentro de 50 ms não geram fila, apenas guardam o mais recente.
        assert_eq!(c.ao_arrastar(NivelVolume::limitar(60), t10), None);
        assert_eq!(c.ao_arrastar(NivelVolume::limitar(70), t20), None);
        // Ao atingir 50 ms, o novo valor sai e o intermediário (60) foi descartado.
        assert_eq!(
            c.ao_arrastar(NivelVolume::limitar(80), t50),
            Some(NivelVolume::limitar(80))
        );
    }

    #[test]
    fn controlador_arraste_envia_valor_final_ao_soltar_e_respeita_cancelar() {
        let mut c = ControladorArraste::default();
        let t0 = std::time::Instant::now();
        let t10 = t0 + std::time::Duration::from_millis(10);
        let t20 = t0 + std::time::Duration::from_millis(20);

        assert_eq!(
            c.ao_arrastar(NivelVolume::limitar(30), t0),
            Some(NivelVolume::limitar(30))
        );
        assert_eq!(c.ao_arrastar(NivelVolume::limitar(40), t10), None);
        // Ao soltar, envia o valor final pendente.
        assert_eq!(c.ao_soltar(t20), Some(NivelVolume::limitar(40)));
        // Soltar de novo sem mudança não envia nada.
        assert_eq!(c.ao_soltar(t20), None);

        // Cancelar ao desconectar descarta pendente.
        assert_eq!(
            c.ao_arrastar(
                NivelVolume::limitar(25),
                t20 + std::time::Duration::from_millis(5)
            ),
            None
        );
        c.cancelar();
        assert_eq!(
            c.ao_soltar(t20 + std::time::Duration::from_millis(15)),
            None
        );
    }

    #[test]
    fn estado_volume_aplica_regras_de_mudo_da_fr003() {
        let inicial = EstadoVolume {
            nivel: NivelVolume::limitar(60),
            silenciado: false,
        };
        let silenciado = inicial.alternar_silenciado();
        assert_eq!(silenciado.nivel.valor(), 60);
        assert!(silenciado.silenciado);

        let reativado = silenciado.alternar_silenciado();
        assert_eq!(reativado, inicial);

        // Mover para > 0% enquanto silenciado reativa automaticamente.
        let movido = silenciado.aplicar_nivel(NivelVolume::limitar(35));
        assert_eq!(movido.nivel.valor(), 35);
        assert!(!movido.silenciado);

        // Ajustar para 0% não ativa o mudo automaticamente.
        let zerado = inicial.aplicar_nivel(NivelVolume::MINIMO);
        assert_eq!(zerado.nivel.valor(), 0);
        assert!(!zerado.silenciado);

        // Ajustar para 0% quando já silenciado mantém silenciado.
        let zerado_mudo = silenciado.aplicar_nivel(NivelVolume::MINIMO);
        assert_eq!(zerado_mudo.nivel.valor(), 0);
        assert!(zerado_mudo.silenciado);
    }
}
