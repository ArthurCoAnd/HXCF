// Sem janela de console no Windows em builds de release.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod aviso_bateria;
mod bandeja;
mod inicio_automatico;
mod janela;
mod mensagens;
mod notificacao;
mod preferencias;
mod tema;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui;
use hxcf_nucleo::{
    ConfigMonitor, ControleAudioSistema, ControleMonitorVolume, EstadoConexao, EstadoVolume,
    EventoAudio, EventoConexao, Monitor, MonitorVolume, Retrato, TransporteHidapi,
};

use crate::aviso_bateria::AvisoBateria;
use crate::preferencias::Preferencias;

/// Uma consulta de status a cada 5 s enquanto `Conectado` traz a bateria (FR-002 da 002).
const INTERVALO_BATERIA: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct Estado {
    pub retrato: Option<Retrato>,
    pub aviso: Option<(&'static str, Instant)>,
    pub erro_inicial: Option<&'static str>,
    pub volume: Option<EstadoVolume>,
    pub audio_indisponivel: bool,
    pub erro_audio: Option<(&'static str, Instant)>,
    /// Lidas ao iniciar; a janela altera `aviso_bateria_baixa`.
    pub preferencias: Preferencias,
    /// A última notificação de bateria baixa falhou (não é repetida).
    pub falha_notificacao: bool,
    /// Pedido da bandeja para mostrar a janela.
    pub abrir_janela: bool,
    /// Incrementada a cada mudança, para a bandeja saber quando se atualizar.
    pub versao: u64,
}

/// Estado compartilhado entre o monitor, a bandeja e a janela.
#[derive(Default)]
pub struct Compartilhado {
    estado: Mutex<Estado>,
    contexto: Mutex<Option<egui::Context>>,
}

impl Compartilhado {
    pub fn estado(&self) -> MutexGuard<'_, Estado> {
        self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Acorda a janela (mesmo escondida, `App::logic` roda).
    pub fn acordar(&self) {
        if let Some(ctx) = &*self.contexto.lock().unwrap_or_else(PoisonError::into_inner) {
            ctx.request_repaint();
        }
    }

    fn definir_contexto(&self, ctx: egui::Context) {
        *self.contexto.lock().unwrap_or_else(PoisonError::into_inner) = Some(ctx);
    }
}

/// Repassa os eventos do monitor para o estado compartilhado.
fn repassar(
    monitor: Monitor,
    controle_volume: Option<ControleMonitorVolume>,
    compartilhado: Arc<Compartilhado>,
) {
    thread::spawn(move || {
        // Aqui, e não na janela, para avisar mesmo com a janela escondida (research R9).
        let mut aviso_bateria = AvisoBateria::novo();
        for evento in monitor.eventos() {
            let mut notificar = None;
            {
                let mut e = compartilhado.estado();
                match evento {
                    EventoConexao::Estado(r) => {
                        if let Some(cv) = &controle_volume {
                            cv.atualizar_conexao(matches!(r.estado, EstadoConexao::Conectado(_)));
                        }
                        let ligado = e.preferencias.aviso_bateria_baixa;
                        if aviso_bateria.observar(r.bateria.as_ref(), ligado) {
                            notificar = r.bateria.and_then(|b| b.nivel).map(|n| n.valor());
                        }
                        e.retrato = Some(r);
                    }
                    EventoConexao::Aviso(erro) => {
                        e.aviso = Some((mensagens::texto_aviso(&erro), Instant::now()));
                    }
                }
                e.versao += 1;
            }
            // Fora da trava: a chamada ao SO pode demorar.
            if let Some(nivel) = notificar {
                let resultado = notificacao::mostrar(
                    mensagens::TITULO_NOTIFICACAO_BATERIA,
                    &mensagens::corpo_notificacao_bateria(nivel),
                );
                if let Err(erro) = &resultado {
                    eprintln!("{erro}");
                }
                compartilhado.estado().falha_notificacao = resultado.is_err();
            }
            compartilhado.acordar();
        }
    });
}

fn repassar_audio(monitor_volume: MonitorVolume, compartilhado: Arc<Compartilhado>) {
    thread::spawn(move || {
        for evento in monitor_volume.eventos() {
            {
                let mut e = compartilhado.estado();
                match evento {
                    EventoAudio::Atualizado(estado) => {
                        e.volume = Some(estado);
                        e.audio_indisponivel = false;
                        e.erro_audio = None;
                    }
                    EventoAudio::Indisponivel => {
                        e.volume = None;
                        e.audio_indisponivel = true;
                        e.erro_audio = None;
                    }
                    EventoAudio::Desabilitado => {
                        e.volume = None;
                        e.audio_indisponivel = false;
                        e.erro_audio = None;
                    }
                    EventoAudio::Erro(erro) => {
                        e.erro_audio = Some((mensagens::texto_erro_audio(&erro), Instant::now()));
                    }
                }
                e.versao += 1;
            }
            compartilhado.acordar();
        }
    });
}

fn main() -> eframe::Result {
    let na_bandeja = std::env::args().any(|a| a == inicio_automatico::ARGUMENTO_BANDEJA);
    let compartilhado = Arc::new(Compartilhado::default());
    let preferencias = preferencias::diretorio_do_usuario()
        .map(|d| Preferencias::ler(&d))
        .unwrap_or_default();
    compartilhado.estado().preferencias = preferencias;
    let config = ConfigMonitor {
        intervalo_consulta_periodica: Some(INTERVALO_BATERIA),
        carga_completa_experimental: preferencias.carga_completa_experimental,
        ..ConfigMonitor::default()
    };

    let controle_volume = match ControleAudioSistema::novo() {
        Ok(controle) => {
            let mv = MonitorVolume::iniciar(controle);
            let cv = mv.controle();
            repassar_audio(mv, compartilhado.clone());
            Some(cv)
        }
        Err(_) => {
            compartilhado.estado().audio_indisponivel = true;
            None
        }
    };

    match TransporteHidapi::novo() {
        Ok(t) => repassar(
            Monitor::iniciar(t, config),
            controle_volume.clone(),
            compartilhado.clone(),
        ),
        Err(_) => compartilhado.estado().erro_inicial = Some(mensagens::FALHA_INICIAR_HID),
    }

    let bandeja = bandeja::criar(compartilhado.clone());
    // Sem bandeja, a janela é a única interface (research R11).
    let visivel = !(na_bandeja && bandeja.is_some());
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("HXCF")
            .with_inner_size([tema::LARGURA_JANELA, tema::ALTURA_MINIMA_JANELA])
            .with_min_inner_size([tema::LARGURA_JANELA, tema::ALTURA_MINIMA_JANELA])
            .with_max_inner_size([tema::LARGURA_JANELA, f32::INFINITY])
            .with_visible(visivel),
        ..Default::default()
    };
    eframe::run_native(
        "HXCF",
        opcoes,
        Box::new(move |cc| {
            compartilhado.definir_contexto(cc.egui_ctx.clone());
            // Seleção e foco na cor primária (DESIGN.md §6.7).
            cc.egui_ctx.all_styles_mut(|s| {
                s.visuals.selection.bg_fill = tema::VERMELHO_700;
                s.visuals.selection.stroke.color = egui::Color32::WHITE;
            });
            Ok(Box::new(janela::Janela::nova(
                compartilhado,
                bandeja,
                controle_volume,
            )))
        }),
    )
}
