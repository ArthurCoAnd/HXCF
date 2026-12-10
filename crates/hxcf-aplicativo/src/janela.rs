//! Janela de status (DESIGN.md §6): cabeçalho com chip de conexão e cartões de vidro.

use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Mesh, Pos2, RichText, Shadow,
    Stroke, Ui, ViewportCommand,
};

use crate::Compartilhado;
use crate::bandeja::Bandeja;
use crate::inicio_automatico::InicioAutomatico;
use crate::mensagens::{
    self, ApresentacaoBateria, FALHA_ATIVAR_INICIO, FALHA_DESATIVAR_INICIO, FALHA_NOTIFICACAO,
    FALHA_SALVAR_PREFERENCIA, OPCAO_AVISO_BATERIA, TomBateria,
};
use crate::preferencias;
use crate::tema::{self, Paleta};

/// Toasts somem depois de 4 s (DESIGN.md §6.8).
const DURACAO_AVISO: Duration = Duration::from_secs(4);

pub struct Janela {
    compartilhado: Arc<Compartilhado>,
    bandeja: Option<Bandeja>,
    inicio: Option<InicioAutomatico>,
    inicio_ativado: bool,
    erro_inicio: Option<&'static str>,
    erro_preferencia: Option<&'static str>,
}

impl Janela {
    pub fn nova(compartilhado: Arc<Compartilhado>, bandeja: Option<Bandeja>) -> Self {
        let inicio = InicioAutomatico::do_usuario();
        let inicio_ativado = inicio.as_ref().is_some_and(InicioAutomatico::ativado);
        Self {
            compartilhado,
            bandeja,
            inicio,
            inicio_ativado,
            erro_inicio: None,
            erro_preferencia: None,
        }
    }

    fn alternar_inicio(&mut self, ativar: bool) {
        let Some(inicio) = &self.inicio else {
            return;
        };
        let resultado = std::env::current_exe()
            .map_err(Into::into)
            .and_then(|exe| inicio.definir(ativar, &exe));
        self.erro_inicio = resultado.is_err().then_some(if ativar {
            FALHA_ATIVAR_INICIO
        } else {
            FALHA_DESATIVAR_INICIO
        });
        // A caixa sempre mostra o estado real do SO.
        self.inicio_ativado = inicio.ativado();
    }

    /// FR-005: grava a preferência; em falha, a caixa volta ao valor em uso.
    fn alternar_aviso_bateria(&mut self, ligar: bool) {
        let mut novas = self.compartilhado.estado().preferencias;
        novas.aviso_bateria_baixa = ligar;
        let gravou = preferencias::diretorio_do_usuario().is_some_and(|d| novas.gravar(&d).is_ok());
        self.erro_preferencia = (!gravou).then_some(FALHA_SALVAR_PREFERENCIA);
        if gravou {
            self.compartilhado.estado().preferencias = novas;
        }
    }
}

impl eframe::App for Janela {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(b) = &mut self.bandeja {
            b.atualizar(&self.compartilhado);
            // Com bandeja, fechar a janela só a esconde.
            if ctx.input(|i| i.viewport().close_requested()) {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            }
        }
        if std::mem::take(&mut self.compartilhado.estado().abrir_janela) {
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let p = tema::paleta(ui.ctx().theme());
        let (retrato, aviso, erro_inicial, aviso_bateria_ligado, falha_notificacao) = {
            let e = self.compartilhado.estado();
            let aviso = e
                .aviso
                .filter(|(_, quando)| quando.elapsed() < DURACAO_AVISO)
                .map(|(texto, quando)| (texto, DURACAO_AVISO.saturating_sub(quando.elapsed())));
            (
                e.retrato.clone(),
                aviso,
                e.erro_inicial,
                e.preferencias.aviso_bateria_baixa,
                e.falha_notificacao,
            )
        };
        let bateria =
            mensagens::apresentar_bateria(retrato.as_ref().and_then(|r| r.bateria.as_ref()));
        if let Some((_, resta)) = aviso {
            ui.ctx().request_repaint_after(resta);
        }
        let a = mensagens::apresentar(retrato.as_ref().map(|r| &r.estado));

        pintar_fundo(ui, p);
        Frame::NONE
            .inner_margin(Margin::same(tema::MARGEM_JANELA))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(texto("HXCF", tema::TEXTO_TITULO, p.texto).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        chip(ui, p, a.chip, p.cor(a.tom));
                    });
                });
                ui.add_space(tema::INTERVALO_CARTOES);

                cartao(ui, p, |ui| {
                    ui.label(texto("Conexão", tema::TEXTO_SUBTITULO, p.texto).strong());
                    ui.add_space(f32::from(tema::ESPACO_2));
                    ui.label(texto(&a.titulo, tema::TEXTO_CORPO, p.texto));
                    if let Some(acao) = erro_inicial.or(a.acao) {
                        ui.label(texto(acao, tema::TEXTO_CORPO, p.texto_secundario));
                    }
                    if let Some(extras) =
                        retrato.and_then(|r| mensagens::texto_extras(r.receptores_extras))
                    {
                        ui.label(texto(extras, tema::TEXTO_LEGENDA, p.texto_secundario));
                    }
                    if let Some((aviso, _)) = aviso {
                        ui.add_space(f32::from(tema::ESPACO_2));
                        ui.label(texto(aviso, tema::TEXTO_CORPO, p.erro));
                    }
                });
                ui.add_space(tema::INTERVALO_CARTOES);

                cartao(ui, p, |ui| {
                    ui.label(texto("Bateria", tema::TEXTO_SUBTITULO, p.texto).strong());
                    ui.add_space(f32::from(tema::ESPACO_2));
                    let cor = match bateria.tom {
                        TomBateria::Normal => p.texto,
                        TomBateria::Baixa => p.aviso,
                        TomBateria::Critica => tema::VERMELHO_A400,
                    };
                    ui.vertical_centered(|ui| {
                        anel(ui, p, &bateria, cor);
                        if let Some(linha) = bateria.linha {
                            ui.add_space(f32::from(tema::ESPACO_2));
                            let rotulo = if bateria.carregando {
                                // Raio pulsando devagar (DESIGN.md §6.3).
                                let t = ui.input(|i| i.time) as f32;
                                let alfa = 0.6 + 0.4 * (t * 2.0).sin().abs();
                                ui.ctx().request_repaint_after(Duration::from_millis(50));
                                RichText::new(format!("⚡ {linha}"))
                                    .size(tema::TEXTO_CORPO)
                                    .color(p.texto.gamma_multiply(alfa))
                            } else {
                                let cor_linha = if bateria.tom == TomBateria::Normal {
                                    p.texto_secundario
                                } else {
                                    cor
                                };
                                texto(linha, tema::TEXTO_CORPO, cor_linha)
                            };
                            ui.label(rotulo);
                        }
                    });
                    ui.add_space(f32::from(tema::ESPACO_3));
                    let mut marcado = aviso_bateria_ligado;
                    let rotulo = texto(OPCAO_AVISO_BATERIA, tema::TEXTO_ROTULO, p.texto);
                    if ui.checkbox(&mut marcado, rotulo).changed() {
                        self.alternar_aviso_bateria(marcado);
                    }
                    for erro in [
                        self.erro_preferencia,
                        falha_notificacao.then_some(FALHA_NOTIFICACAO),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        ui.label(texto(erro, tema::TEXTO_LEGENDA, p.erro));
                    }
                });
                ui.add_space(tema::INTERVALO_CARTOES);

                if self.inicio.is_some() {
                    cartao(ui, p, |ui| {
                        let mut marcado = self.inicio_ativado;
                        let rotulo = texto("Iniciar com o sistema", tema::TEXTO_ROTULO, p.texto);
                        if ui.checkbox(&mut marcado, rotulo).changed() {
                            self.alternar_inicio(marcado);
                        }
                        if let Some(erro) = self.erro_inicio {
                            ui.label(texto(erro, tema::TEXTO_LEGENDA, p.erro));
                        }
                    });
                }
            });
    }
}

fn texto(t: &str, tamanho: f32, cor: Color32) -> RichText {
    RichText::new(t).size(tamanho).color(cor)
}

/// Cartão de vidro (DESIGN.md §3, com o preenchimento opaco do fallback).
fn cartao(ui: &mut Ui, p: &Paleta, conteudo: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(p.vidro)
        .stroke(Stroke::new(1.0, p.borda_vidro))
        .corner_radius(CornerRadius::same(tema::RAIO_CARTAO))
        .inner_margin(Margin::same(tema::ESPACO_4))
        .shadow(Shadow {
            offset: [0, 8],
            blur: 32,
            spread: 0,
            color: p.sombra,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            conteudo(ui);
        });
}

/// Anel de bateria com a porcentagem no centro (DESIGN.md §6.3).
fn anel(ui: &mut Ui, p: &Paleta, b: &ApresentacaoBateria, cor: Color32) {
    let lado = tema::DIAMETRO_ANEL;
    let (area, _) = ui.allocate_exact_size(egui::vec2(lado, lado), egui::Sense::hover());
    let pintor = ui.painter();
    let centro = area.center();
    let raio = (lado - tema::ESPESSURA_ANEL) / 2.0;
    pintor.circle_stroke(
        centro,
        raio,
        Stroke::new(tema::ESPESSURA_ANEL, p.borda_vidro),
    );
    if b.fracao > 0.0 {
        let preenchimento = match b.tom {
            TomBateria::Normal => tema::VERMELHO_500,
            _ => cor,
        };
        // Começa no topo e segue no sentido horário.
        let passos = (64.0 * b.fracao).ceil().max(2.0) as usize;
        let pontos: Vec<Pos2> = (0..=passos)
            .map(|i| {
                let angulo = -std::f32::consts::FRAC_PI_2
                    + std::f32::consts::TAU * b.fracao * i as f32 / passos as f32;
                centro + raio * egui::vec2(angulo.cos(), angulo.sin())
            })
            .collect();
        let brilho = Stroke::new(tema::ESPESSURA_ANEL * 2.0, tema::BRILHO_ANEL);
        pintor.add(egui::Shape::line(pontos.clone(), brilho));
        pintor.add(egui::Shape::line(
            pontos,
            Stroke::new(tema::ESPESSURA_ANEL, preenchimento),
        ));
    }
    // Monoespaçada: algarismos tabulares, o número não "pula" ao mudar.
    pintor.text(
        centro,
        egui::Align2::CENTER_CENTER,
        &b.centro,
        egui::FontId::monospace(tema::TEXTO_DESTAQUE),
        cor,
    );
}

/// Chip de conexão: pílula com ponto colorido e rótulo (DESIGN.md §6.2).
fn chip(ui: &mut Ui, p: &Paleta, rotulo: &str, cor_ponto: Color32) {
    Frame::new()
        .fill(p.vidro_elevado)
        .stroke(Stroke::new(1.0, p.borda_vidro))
        .corner_radius(CornerRadius::same(tema::RAIO_CHIP))
        .inner_margin(Margin::symmetric(tema::ESPACO_3, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, cor_ponto);
                ui.label(texto(rotulo, tema::TEXTO_ROTULO, p.texto));
            });
        });
}

/// Fundo estático com duas manchas radiais (DESIGN.md §2.3).
fn pintar_fundo(ui: &Ui, p: &Paleta) {
    let area = ui.max_rect();
    let pintor = ui.painter();
    pintor.rect_filled(area, 0.0, p.fundo_base);
    let largura = area.width();
    mancha(ui, area.left_top(), largura * 0.6, p.mancha_1);
    mancha(ui, area.right_bottom(), largura * 0.45, p.mancha_2);
}

/// Gradiente radial: centro na cor, borda transparente.
fn mancha(ui: &Ui, centro: Pos2, raio: f32, cor: Color32) {
    const SEGMENTOS: u32 = 48;
    let mut malha = Mesh::default();
    malha.colored_vertex(centro, cor);
    for i in 0..=SEGMENTOS {
        let angulo = i as f32 / SEGMENTOS as f32 * std::f32::consts::TAU;
        malha.colored_vertex(
            centro + raio * egui::vec2(angulo.cos(), angulo.sin()),
            Color32::TRANSPARENT,
        );
        if i > 0 {
            malha.add_triangle(0, i, i + 1);
        }
    }
    ui.painter().add(malha);
}
