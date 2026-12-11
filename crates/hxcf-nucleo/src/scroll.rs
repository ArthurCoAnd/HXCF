//! Controle experimental da roda de volume (scroll) do HyperX Cloud Flight.
//! Contrato em `specs/005-scroll-toggle/contracts/core-api.md`.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::bloqueio_scroll::BloqueadorScroll;

/// Mecanismo usado para bloquear a roda de volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModoScroll {
    PeloHeadset,
    PeloAplicativo,
}

/// Motivo de indisponibilidade do controle de scroll no ambiente atual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoIndisponibilidadeScroll {
    PlataformaSemSuporte,
    SemPermissao,
    DispositivoNaoEncontrado,
}

/// Capacidade atual do bloqueio na plataforma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisponibilidadeScroll {
    Disponivel(ModoScroll),
    Indisponivel(MotivoIndisponibilidadeScroll),
}

/// Estado efetivamente confirmado do controle de scroll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoScroll {
    pub desabilitado: bool,
    pub modo: ModoScroll,
}

/// Erros tipados retornados pelo bloqueador de scroll.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroScroll {
    #[error("bloqueio de scroll indisponível nesta plataforma sem privilégios de administrador")]
    PlataformaSemSuporte,
    #[error("sem permissão para acessar o controle de scroll do headset")]
    SemPermissao,
    #[error("controle de scroll do headset não encontrado")]
    DispositivoNaoEncontrado,
    #[error("falha de E/S ao configurar o bloqueio de scroll: {0}")]
    FalhaIo(String),
}

/// Eventos emitidos pelo `MonitorScroll` para a interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoScroll {
    Atualizado(EstadoScroll),
    Indisponivel(MotivoIndisponibilidadeScroll),
    Desabilitado,
    Erro(ErroScroll),
}

enum Comando {
    Conexao(bool),
    Experimental(bool),
    Desabilitado(bool),
    Encerrar(Sender<()>),
}

/// Gerencia o bloqueio de scroll em thread dedicada.
pub struct MonitorScroll {
    eventos: Receiver<EventoScroll>,
    envio: Sender<Comando>,
    thread: Option<JoinHandle<()>>,
}

/// Controle compartilhável para enviar comandos ao `MonitorScroll`.
#[derive(Clone)]
pub struct ControleMonitorScroll {
    envio: Sender<Comando>,
}

impl MonitorScroll {
    pub fn iniciar<B: BloqueadorScroll + 'static>(
        bloqueador: B,
        experimental_inicial: bool,
        desabilitado_inicial: bool,
    ) -> Self {
        let (tx_ev, rx_ev) = mpsc::channel();
        let (tx_cmd, rx_cmd) = mpsc::channel();
        let thread = thread::spawn(move || {
            executar_monitor(
                bloqueador,
                experimental_inicial,
                desabilitado_inicial,
                rx_cmd,
                tx_ev,
            );
        });
        Self {
            eventos: rx_ev,
            envio: tx_cmd,
            thread: Some(thread),
        }
    }

    pub fn controle(&self) -> ControleMonitorScroll {
        ControleMonitorScroll {
            envio: self.envio.clone(),
        }
    }

    pub fn eventos(&self) -> &Receiver<EventoScroll> {
        &self.eventos
    }
}

impl Drop for MonitorScroll {
    fn drop(&mut self) {
        let (tx, rx) = mpsc::channel();
        if self.envio.send(Comando::Encerrar(tx)).is_ok() {
            let _ = rx.recv_timeout(Duration::from_millis(500));
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl ControleMonitorScroll {
    pub fn atualizar_conexao(&self, conectado: bool) {
        let _ = self.envio.send(Comando::Conexao(conectado));
    }

    pub fn definir_experimental(&self, ativado: bool) {
        let _ = self.envio.send(Comando::Experimental(ativado));
    }

    pub fn definir_desabilitado(&self, desabilitado: bool) {
        let _ = self.envio.send(Comando::Desabilitado(desabilitado));
    }

    /// Libera qualquer bloqueio ativo e encerra a thread do monitor de forma limpa.
    pub fn encerrar(&self) {
        let (tx, rx) = mpsc::channel();
        if self.envio.send(Comando::Encerrar(tx)).is_ok() {
            let _ = rx.recv_timeout(Duration::from_millis(500));
        }
    }
}

fn executar_monitor<B: BloqueadorScroll>(
    mut bloqueador: B,
    mut experimental: bool,
    mut desabilitado_preferido: bool,
    rx_cmd: Receiver<Comando>,
    tx_ev: Sender<EventoScroll>,
) {
    let mut conectado = false;
    let mut estado_confirmado: Option<EstadoScroll> = None;

    if !experimental {
        let _ = tx_ev.send(EventoScroll::Desabilitado);
    }

    while let Ok(cmd) = rx_cmd.recv() {
        match cmd {
            Comando::Encerrar(ack) => {
                liberar_se_ativo(&mut bloqueador, &mut estado_confirmado);
                let _ = ack.send(());
                break;
            }
            Comando::Conexao(novo) => {
                if novo == conectado {
                    continue;
                }
                conectado = novo;
                if !conectado || !experimental {
                    liberar_se_ativo(&mut bloqueador, &mut estado_confirmado);
                    let _ = tx_ev.send(EventoScroll::Desabilitado);
                } else {
                    reavaliar_e_aplicar(
                        &mut bloqueador,
                        desabilitado_preferido,
                        &mut estado_confirmado,
                        &tx_ev,
                    );
                }
            }
            Comando::Experimental(ativado) => {
                if ativado == experimental {
                    continue;
                }
                experimental = ativado;
                if !experimental {
                    liberar_se_ativo(&mut bloqueador, &mut estado_confirmado);
                    let _ = tx_ev.send(EventoScroll::Desabilitado);
                } else if conectado {
                    reavaliar_e_aplicar(
                        &mut bloqueador,
                        desabilitado_preferido,
                        &mut estado_confirmado,
                        &tx_ev,
                    );
                } else {
                    estado_confirmado = None;
                    let _ = tx_ev.send(EventoScroll::Desabilitado);
                }
            }
            Comando::Desabilitado(novo) => {
                desabilitado_preferido = novo;
                if !conectado || !experimental {
                    continue;
                }
                let DisponibilidadeScroll::Disponivel(modo) = bloqueador.disponibilidade() else {
                    continue;
                };
                match bloqueador.definir_desabilitado(novo) {
                    Ok(estado) => {
                        estado_confirmado = Some(estado);
                        let _ = tx_ev.send(EventoScroll::Atualizado(estado));
                    }
                    Err(erro) => {
                        let _ = tx_ev.send(EventoScroll::Erro(erro));
                        let confirmado = estado_confirmado.unwrap_or(EstadoScroll {
                            desabilitado: false,
                            modo,
                        });
                        estado_confirmado = Some(confirmado);
                        let _ = tx_ev.send(EventoScroll::Atualizado(confirmado));
                    }
                }
            }
        }
    }
}

fn liberar_se_ativo<B: BloqueadorScroll>(
    bloqueador: &mut B,
    estado_confirmado: &mut Option<EstadoScroll>,
) {
    if estado_confirmado.is_some_and(|e| e.desabilitado) {
        let _ = bloqueador.definir_desabilitado(false);
    }
    *estado_confirmado = None;
}

fn reavaliar_e_aplicar<B: BloqueadorScroll>(
    bloqueador: &mut B,
    desabilitado_preferido: bool,
    estado_confirmado: &mut Option<EstadoScroll>,
    tx_ev: &Sender<EventoScroll>,
) {
    match bloqueador.disponibilidade() {
        DisponibilidadeScroll::Indisponivel(motivo) => {
            *estado_confirmado = None;
            let _ = tx_ev.send(EventoScroll::Indisponivel(motivo));
        }
        DisponibilidadeScroll::Disponivel(modo) => {
            if !desabilitado_preferido {
                let estado = EstadoScroll {
                    desabilitado: false,
                    modo,
                };
                *estado_confirmado = Some(estado);
                let _ = tx_ev.send(EventoScroll::Atualizado(estado));
                return;
            }
            match bloqueador.definir_desabilitado(true) {
                Ok(estado) => {
                    *estado_confirmado = Some(estado);
                    let _ = tx_ev.send(EventoScroll::Atualizado(estado));
                }
                Err(erro) => {
                    let _ = tx_ev.send(EventoScroll::Erro(erro));
                    let fallback = EstadoScroll {
                        desabilitado: false,
                        modo,
                    };
                    *estado_confirmado = Some(fallback);
                    let _ = tx_ev.send(EventoScroll::Atualizado(fallback));
                }
            }
        }
    }
}
