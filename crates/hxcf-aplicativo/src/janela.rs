//! Janela de status (DESIGN.md §6): cabeçalho com chip de conexão e cartões de vidro.

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Key, Layout, Margin, Mesh, Pos2, Rect, RichText,
    Sense, Shadow, Stroke, Ui, ViewportCommand,
};
use hxcf_nucleo::{
    ControladorArraste, ControleMonitorScroll, ControleMonitorVolume, EstadoConexao, EstadoVolume,
    MotivoIndisponibilidadeScroll, NivelVolume,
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
    controle_volume: Option<ControleMonitorVolume>,
    controle_scroll: ControleMonitorScroll,
    controlador_arraste: ControladorArraste,
    arrastando_volume: Option<NivelVolume>,
    inicio: Option<InicioAutomatico>,
    inicio_ativado: bool,
    erro_inicio: Option<&'static str>,
    erro_preferencia: Option<&'static str>,
}

impl Janela {
    pub fn nova(
        compartilhado: Arc<Compartilhado>,
        bandeja: Option<Bandeja>,
        controle_volume: Option<ControleMonitorVolume>,
        controle_scroll: ControleMonitorScroll,
    ) -> Self {
        let inicio = InicioAutomatico::do_usuario();
        let inicio_ativado = inicio.as_ref().is_some_and(InicioAutomatico::ativado);
        Self {
            compartilhado,
            bandeja,
            controle_volume,
            controle_scroll,
            controlador_arraste: ControladorArraste::default(),
            arrastando_volume: None,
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

    fn alternar_scroll_desabilitado(&mut self, desabilitar: bool) {
        let mut novas = self.compartilhado.estado().preferencias;
        novas.scroll_desabilitado = desabilitar;
        let gravou = preferencias::diretorio_do_usuario().is_some_and(|d| novas.gravar(&d).is_ok());
        self.erro_preferencia = (!gravou).then_some(FALHA_SALVAR_PREFERENCIA);
        if gravou {
            self.compartilhado.estado().preferencias = novas;
        }
        self.controle_scroll.definir_desabilitado(desabilitar);
    }

    fn cartao_volume(
        &mut self,
        ui: &mut Ui,
        p: &Paleta,
        conectado: bool,
        estado_volume: Option<EstadoVolume>,
        audio_indisponivel: bool,
        erro_audio: Option<&'static str>,
    ) {
        let habilitado = conectado && !audio_indisponivel && estado_volume.is_some();
        if !habilitado {
            self.arrastando_volume = None;
            self.controlador_arraste.cancelar();
        }
        let opacidade = if habilitado {
            1.0
        } else {
            tema::OPACIDADE_DESABILITADO
        };
        let nivel_exibido = if habilitado {
            self.arrastando_volume
                .or_else(|| estado_volume.map(|v| v.nivel))
        } else {
            None
        };
        let silenciado = estado_volume.is_some_and(|v| v.silenciado);

        cartao(ui, p, |ui| {
            ui.label(
                texto(
                    mensagens::TITULO_VOLUME,
                    tema::TEXTO_SUBTITULO,
                    p.texto.gamma_multiply(opacidade),
                )
                .strong(),
            );
            ui.add_space(f32::from(tema::ESPACO_2));

            ui.horizontal(|ui| {
                if botao_mudo(ui, p, silenciado, habilitado, opacidade)
                    && let Some(cv) = &self.controle_volume
                {
                    cv.definir_silenciado(!silenciado);
                }
                let largura_slider =
                    (ui.available_width() - tema::LARGURA_VALOR_VOLUME - f32::from(tema::ESPACO_2))
                        .max(60.0);
                if let Some(novo) = self.slider_volume(
                    ui,
                    p,
                    largura_slider,
                    nivel_exibido.unwrap_or(NivelVolume::MINIMO),
                    silenciado,
                    habilitado,
                    opacidade,
                ) && let Some(cv) = &self.controle_volume
                {
                    cv.definir_nivel(novo);
                }

                ui.allocate_ui_with_layout(
                    egui::vec2(tema::LARGURA_VALOR_VOLUME, tema::TAMANHO_BOTAO_MUDO),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        let rotulo = mensagens::formatar_volume(nivel_exibido);
                        ui.label(
                            RichText::new(rotulo)
                                .monospace()
                                .size(tema::TEXTO_CORPO)
                                .color(p.texto.gamma_multiply(opacidade)),
                        );
                    },
                );
            });

            if habilitado && silenciado {
                ui.add_space(4.0);
                ui.label(texto(
                    mensagens::TEXTO_SILENCIADO,
                    tema::TEXTO_LEGENDA,
                    p.texto_secundario,
                ));
            }

            if conectado && audio_indisponivel {
                ui.add_space(f32::from(tema::ESPACO_2));
                ui.label(texto(
                    mensagens::AUDIO_INDISPONIVEL,
                    tema::TEXTO_LEGENDA,
                    p.aviso,
                ));
            }
            if let Some(erro) = erro_audio {
                ui.add_space(f32::from(tema::ESPACO_2));
                ui.label(texto(erro, tema::TEXTO_LEGENDA, p.erro));
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn slider_volume(
        &mut self,
        ui: &mut Ui,
        p: &Paleta,
        largura: f32,
        nivel: NivelVolume,
        silenciado: bool,
        habilitado: bool,
        opacidade: f32,
    ) -> Option<NivelVolume> {
        let sentido = if habilitado {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        };
        let (area, resposta) =
            ui.allocate_exact_size(egui::vec2(largura, tema::TAMANHO_BOTAO_MUDO), sentido);
        resposta.widget_info(|| {
            let mut info = egui::WidgetInfo::new(egui::Role::Slider);
            info.label = Some(mensagens::NOME_ACESSIVEL_SLIDER.into());
            info.value = Some(f64::from(nivel.valor()));
            info.enabled = habilitado;
            info
        });

        let raio_alca = tema::DIAMETRO_ALCA_VOLUME / 2.0;
        let esquerda = area.left() + raio_alca;
        let direita = (area.right() - raio_alca).max(esquerda + 1.0);
        let centro_y = area.center().y;
        let trilha = Rect::from_min_max(
            Pos2::new(esquerda, centro_y - tema::ALTURA_TRILHA_VOLUME / 2.0),
            Pos2::new(direita, centro_y + tema::ALTURA_TRILHA_VOLUME / 2.0),
        );

        let mut enviar = None;
        if habilitado {
            if (resposta.dragged() || resposta.clicked())
                && let Some(pos) = resposta.interact_pointer_pos()
            {
                let fracao = ((pos.x - trilha.left()) / trilha.width()).clamp(0.0, 1.0);
                let novo = NivelVolume::de_fracao(fracao);
                self.arrastando_volume = Some(novo);
                let agora = Instant::now();
                if resposta.drag_stopped() || (resposta.clicked() && !resposta.dragged()) {
                    enviar = self
                        .controlador_arraste
                        .ao_arrastar(novo, agora)
                        .or_else(|| self.controlador_arraste.ao_soltar(agora));
                    self.arrastando_volume = None;
                } else {
                    enviar = self.controlador_arraste.ao_arrastar(novo, agora);
                }
            } else if resposta.drag_stopped() {
                enviar = self.controlador_arraste.ao_soltar(Instant::now());
                self.arrastando_volume = None;
            }

            if resposta.has_focus() {
                let novo_teclado = ui.input(|i| {
                    if i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::ArrowUp) {
                        Some(nivel.ajustar(1))
                    } else if i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowDown) {
                        Some(nivel.ajustar(-1))
                    } else if i.key_pressed(Key::PageUp) {
                        Some(nivel.ajustar(10))
                    } else if i.key_pressed(Key::PageDown) {
                        Some(nivel.ajustar(-10))
                    } else if i.key_pressed(Key::Home) {
                        Some(NivelVolume::MINIMO)
                    } else if i.key_pressed(Key::End) {
                        Some(NivelVolume::MAXIMO)
                    } else {
                        None
                    }
                });
                if let Some(n) = novo_teclado {
                    self.arrastando_volume = None;
                    self.controlador_arraste.cancelar();
                    enviar = Some(n);
                }
            }
        }

        let fracao_visual = if habilitado {
            self.arrastando_volume.unwrap_or(nivel).fracao()
        } else {
            0.0
        };
        let alca_x = trilha.left() + trilha.width() * fracao_visual;
        let preenchido = Rect::from_min_max(trilha.min, Pos2::new(alca_x, trilha.max.y));

        let cor_ativo = if silenciado || !habilitado {
            p.texto_desabilitado.gamma_multiply(opacidade)
        } else {
            tema::VERMELHO_500
        };
        let pintor = ui.painter();
        let raio_trilha = tema::ALTURA_TRILHA_VOLUME / 2.0;
        pintor.rect_filled(trilha, raio_trilha, p.borda_vidro.gamma_multiply(opacidade));
        if fracao_visual > 0.0 {
            pintor.rect_filled(preenchido, raio_trilha, cor_ativo);
        }
        let centro_alca = Pos2::new(alca_x, centro_y);
        pintor.circle(
            centro_alca,
            raio_alca,
            p.vidro_elevado.gamma_multiply(opacidade),
            Stroke::new(1.5, cor_ativo),
        );
        if habilitado && resposta.has_focus() {
            pintor.rect_stroke(
                area.expand(tema::AFASTAMENTO_FOCO),
                tema::RAIO_CARTAO,
                Stroke::new(tema::ESPESSURA_FOCO, tema::VERMELHO_A200),
                egui::StrokeKind::Outside,
            );
        }
        enviar
    }
}

/// Botão de silenciar/reativar à esquerda do slider (DESIGN.md §6.4 e §6.7: mínimo 40×40px).
fn botao_mudo(ui: &mut Ui, p: &Paleta, silenciado: bool, habilitado: bool, opacidade: f32) -> bool {
    let sentido = if habilitado {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (area, resposta) = ui.allocate_exact_size(
        egui::vec2(tema::TAMANHO_BOTAO_MUDO, tema::TAMANHO_BOTAO_MUDO),
        sentido,
    );
    let rotulo = if silenciado {
        mensagens::ACAO_REATIVAR
    } else {
        mensagens::ACAO_SILENCIAR
    };
    resposta.widget_info(|| {
        let mut info = egui::WidgetInfo::new(egui::Role::Button);
        info.label = Some(rotulo.into());
        info.enabled = habilitado;
        info
    });

    let pintor = ui.painter();
    if habilitado && (resposta.hovered() || resposta.is_pointer_button_down_on()) {
        let fundo = if resposta.is_pointer_button_down_on() {
            p.vidro
        } else {
            p.vidro_elevado
        };
        pintor.rect_filled(area, tema::RAIO_CONTROLE, fundo);
    }

    let cor_icone = if silenciado || !habilitado {
        p.texto_desabilitado.gamma_multiply(opacidade)
    } else {
        p.texto
    };
    let c = area.center();
    // Corpo do alto-falante.
    let corpo = vec![
        Pos2::new(c.x - 8.0, c.y - 3.0),
        Pos2::new(c.x - 4.0, c.y - 3.0),
        Pos2::new(c.x + 1.0, c.y - 7.0),
        Pos2::new(c.x + 1.0, c.y + 7.0),
        Pos2::new(c.x - 4.0, c.y + 3.0),
        Pos2::new(c.x - 8.0, c.y + 3.0),
    ];
    pintor.add(egui::Shape::convex_polygon(corpo, cor_icone, Stroke::NONE));

    let traco = Stroke::new(1.8, cor_icone);
    if silenciado {
        pintor.line_segment(
            [
                Pos2::new(c.x + 4.0, c.y - 3.5),
                Pos2::new(c.x + 9.0, c.y + 3.5),
            ],
            traco,
        );
        pintor.line_segment(
            [
                Pos2::new(c.x + 9.0, c.y - 3.5),
                Pos2::new(c.x + 4.0, c.y + 3.5),
            ],
            traco,
        );
    } else {
        pintor.line_segment(
            [Pos2::new(c.x + 4.5, c.y - 3.5), Pos2::new(c.x + 5.5, c.y)],
            traco,
        );
        pintor.line_segment(
            [Pos2::new(c.x + 5.5, c.y), Pos2::new(c.x + 4.5, c.y + 3.5)],
            traco,
        );
        pintor.line_segment(
            [Pos2::new(c.x + 7.5, c.y - 6.0), Pos2::new(c.x + 9.0, c.y)],
            traco,
        );
        pintor.line_segment(
            [Pos2::new(c.x + 9.0, c.y), Pos2::new(c.x + 7.5, c.y + 6.0)],
            traco,
        );
    }

    if habilitado && resposta.has_focus() {
        pintor.rect_stroke(
            area.expand(tema::AFASTAMENTO_FOCO),
            tema::RAIO_CONTROLE,
            Stroke::new(tema::ESPESSURA_FOCO, tema::VERMELHO_A200),
            egui::StrokeKind::Outside,
        );
    }

    if habilitado {
        let clicado = resposta.clicked();
        resposta.on_hover_text(rotulo);
        clicado
    } else {
        false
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
        let (
            retrato,
            aviso,
            erro_inicial,
            aviso_bateria_ligado,
            scroll_desabilitado_pref,
            falha_notificacao,
            estado_volume,
            audio_indisponivel,
            erro_audio,
            estado_scroll,
            scroll_indisponivel,
            erro_scroll,
        ) = {
            let e = self.compartilhado.estado();
            let aviso = e
                .aviso
                .filter(|(_, quando)| quando.elapsed() < DURACAO_AVISO)
                .map(|(texto, quando)| (texto, DURACAO_AVISO.saturating_sub(quando.elapsed())));
            let erro_audio = e
                .erro_audio
                .filter(|(_, quando)| quando.elapsed() < DURACAO_AVISO)
                .map(|(texto, quando)| (texto, DURACAO_AVISO.saturating_sub(quando.elapsed())));
            let erro_scroll = e
                .erro_scroll
                .filter(|(_, quando)| quando.elapsed() < DURACAO_AVISO)
                .map(|(texto, quando)| (texto, DURACAO_AVISO.saturating_sub(quando.elapsed())));
            (
                e.retrato.clone(),
                aviso,
                e.erro_inicial,
                e.preferencias.aviso_bateria_baixa,
                e.preferencias.scroll_desabilitado,
                e.falha_notificacao,
                e.volume,
                e.audio_indisponivel,
                erro_audio,
                e.scroll,
                e.scroll_indisponivel,
                erro_scroll,
            )
        };
        let conectado = retrato
            .as_ref()
            .is_some_and(|r| matches!(r.estado, EstadoConexao::Conectado(_)));
        let bateria =
            mensagens::apresentar_bateria(retrato.as_ref().and_then(|r| r.bateria.as_ref()));
        if let Some((_, resta)) = aviso {
            ui.ctx().request_repaint_after(resta);
        }
        if let Some((_, resta)) = erro_audio {
            ui.ctx().request_repaint_after(resta);
        }
        if let Some((_, resta)) = erro_scroll {
            ui.ctx().request_repaint_after(resta);
        }
        let a = mensagens::apresentar(retrato.as_ref().map(|r| &r.estado));

        pintar_fundo(ui, p);
        Frame::NONE
            .inner_margin(Margin::same(tema::MARGEM_JANELA))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    logo_hxcf(ui, 28.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        chip(ui, p, a.chip, p.cor(a.tom));
                    });
                });
                ui.add_space(tema::INTERVALO_CARTOES);

                let largura_coluna = (ui.available_width() - tema::INTERVALO_CARTOES) / 2.0;
                ui.horizontal_top(|ui| {
                    // Coluna esquerda: Conexão, Volume e Configurações.
                    ui.vertical(|ui| {
                        ui.set_width(largura_coluna);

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

                        self.cartao_volume(
                            ui,
                            p,
                            conectado,
                            estado_volume,
                            audio_indisponivel,
                            erro_audio.map(|(t, _)| t),
                        );
                        ui.add_space(tema::INTERVALO_CARTOES);

                        cartao(ui, p, |ui| {
                            ui.label(
                                texto(
                                    mensagens::TITULO_CONFIGURACOES,
                                    tema::TEXTO_SUBTITULO,
                                    p.texto,
                                )
                                .strong(),
                            );
                            ui.add_space(f32::from(tema::ESPACO_2));
                            if self.inicio.is_some() {
                                let mut marcado = self.inicio_ativado;
                                let rotulo =
                                    texto("Iniciar com o sistema", tema::TEXTO_ROTULO, p.texto);
                                if ui.checkbox(&mut marcado, rotulo).changed() {
                                    self.alternar_inicio(marcado);
                                }
                                if let Some(erro) = self.erro_inicio {
                                    ui.label(texto(erro, tema::TEXTO_LEGENDA, p.erro));
                                }
                                ui.add_space(f32::from(tema::ESPACO_2));
                            }
                            let scroll_habilitado = conectado && scroll_indisponivel.is_none();
                            let mut marcado = if scroll_habilitado {
                                estado_scroll.map_or(scroll_desabilitado_pref, |s| s.desabilitado)
                            } else {
                                scroll_desabilitado_pref
                            };
                            ui.add_enabled_ui(scroll_habilitado, |ui| {
                                let cor = if scroll_habilitado {
                                    p.texto
                                } else {
                                    p.texto_desabilitado
                                };
                                let rotulo = texto(
                                    mensagens::ROTULO_DESABILITAR_SCROLL,
                                    tema::TEXTO_ROTULO,
                                    cor,
                                );
                                if ui.checkbox(&mut marcado, rotulo).changed() {
                                    self.alternar_scroll_desabilitado(marcado);
                                }
                            });
                            if conectado && let Some(motivo) = scroll_indisponivel {
                                let cor = match motivo {
                                    MotivoIndisponibilidadeScroll::SemPermissao => p.erro,
                                    _ => p.aviso,
                                };
                                ui.label(texto(
                                    mensagens::texto_indisponibilidade_scroll(motivo),
                                    tema::TEXTO_LEGENDA,
                                    cor,
                                ));
                            }
                            if let Some((erro, _)) = erro_scroll {
                                ui.label(texto(erro, tema::TEXTO_LEGENDA, p.erro));
                            }
                        });
                    });

                    ui.add_space(tema::INTERVALO_CARTOES);

                    // Coluna direita: Bateria.
                    ui.vertical(|ui| {
                        ui.set_width(largura_coluna);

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
                    });
                });
            });
    }
}

fn texto(t: &str, tamanho: f32, cor: Color32) -> RichText {
    RichText::new(t).size(tamanho).color(cor)
}

/// Logo vetorial do HXCF (fiel a `assets/hxcf-logo.svg`, `viewBox 800x302`).
fn logo_hxcf(ui: &mut Ui, altura: f32) {
    let largura = altura * (800.0 / 302.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(largura, altura), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, "HXCF"));

    let sx = rect.width() / 800.0;
    let sy = rect.height() / 302.0;
    let pt = |x: f32, y: f32| egui::pos2(rect.left() + x * sx, rect.top() + y * sy);
    let cor = tema::VERMELHO_500;
    let painter = ui.painter();

    // H (hastes) + barras de C e F
    let poligonos: [&[(f32, f32)]; 8] = [
        &[
            (108.0, 70.0),
            (144.0, 70.0),
            (112.08, 182.0),
            (76.08, 182.0),
        ],
        &[
            (232.0, 70.0),
            (268.0, 70.0),
            (254.59, 117.06),
            (220.07, 111.87),
        ],
        &[(472.0, 70.0), (618.0, 70.0), (611.45, 93.0), (465.45, 93.0)],
        &[
            (472.0, 70.0),
            (508.0, 70.0),
            (476.08, 182.0),
            (440.08, 182.0),
        ],
        &[
            (446.63, 159.0),
            (592.64, 159.0),
            (586.08, 182.0),
            (440.08, 182.0),
        ],
        &[(642.0, 70.0), (782.0, 70.0), (775.44, 93.0), (635.44, 93.0)],
        &[
            (642.0, 70.0),
            (678.0, 70.0),
            (646.08, 182.0),
            (610.08, 182.0),
        ],
        &[
            (675.89, 116.0),
            (748.89, 116.0),
            (742.9, 137.0),
            (669.9, 137.0),
        ],
    ];
    for pts in poligonos {
        let pontos: Vec<Pos2> = pts.iter().map(|&(x, y)| pt(x, y)).collect();
        painter.add(egui::Shape::convex_polygon(pontos, cor, Stroke::NONE));
    }

    // Travessa curva do H + perna direita inferior
    let h_topo: Vec<Pos2> = (0..=16)
        .map(|i| {
            let t = i as f32 / 16.0;
            let p = quad((141.34, 117.92), (187.98, 124.25), (247.18, 143.06), t);
            pt(p.0, p.1)
        })
        .collect();
    let h_base: Vec<Pos2> = (0..=16)
        .map(|i| {
            let t = i as f32 / 16.0;
            pt(132.2 + (209.2 - 132.2) * t, 150.0)
        })
        .collect();
    pintar_faixa(painter, &h_topo, &h_base, cor);
    painter.add(egui::Shape::convex_polygon(
        vec![
            pt(209.2, 150.0),
            pt(247.18, 143.06),
            pt(236.08, 182.0),
            pt(200.08, 182.0),
        ],
        cor,
        Stroke::NONE,
    ));

    // Traço 1 do X
    let x1_sup: Vec<Pos2> = (0..=24)
        .map(|i| {
            let p = cubica(
                (142.0, 106.0),
                (224.0, 99.0),
                (318.0, 116.0),
                (394.0, 170.0),
                i as f32 / 24.0,
            );
            pt(p.0, p.1)
        })
        .chain((1..=16).map(|i| {
            let p = cubica(
                (394.0, 170.0),
                (438.0, 202.0),
                (466.0, 237.0),
                (484.0, 276.0),
                i as f32 / 16.0,
            );
            pt(p.0, p.1)
        }))
        .collect();
    let x1_inf: Vec<Pos2> = (0..=24)
        .map(|i| {
            let p = cubica(
                (142.0, 106.0),
                (218.0, 118.0),
                (298.0, 138.0),
                (374.0, 184.0),
                i as f32 / 24.0,
            );
            pt(p.0, p.1)
        })
        .chain((1..=16).map(|i| {
            let p = cubica(
                (374.0, 184.0),
                (422.0, 210.0),
                (454.0, 240.0),
                (484.0, 276.0),
                i as f32 / 16.0,
            );
            pt(p.0, p.1)
        }))
        .collect();
    pintar_faixa(painter, &x1_sup, &x1_inf, cor);

    // Traço 2 do X
    let x2_sup: Vec<Pos2> = (0..=24)
        .map(|i| {
            let p = cubica(
                (18.0, 240.0),
                (148.0, 240.0),
                (268.0, 216.0),
                (356.0, 160.0),
                i as f32 / 24.0,
            );
            pt(p.0, p.1)
        })
        .chain((1..=16).map(|i| {
            let p = cubica(
                (356.0, 160.0),
                (408.0, 127.0),
                (442.0, 82.0),
                (460.0, 26.0),
                i as f32 / 16.0,
            );
            pt(p.0, p.1)
        }))
        .collect();
    let x2_inf: Vec<Pos2> = (0..=24)
        .map(|i| {
            let p = cubica(
                (18.0, 240.0),
                (150.0, 264.0),
                (286.0, 254.0),
                (378.0, 188.0),
                i as f32 / 24.0,
            );
            pt(p.0, p.1)
        })
        .chain((1..=16).map(|i| {
            let p = cubica(
                (378.0, 188.0),
                (428.0, 147.0),
                (456.0, 90.0),
                (460.0, 26.0),
                i as f32 / 16.0,
            );
            pt(p.0, p.1)
        }))
        .collect();
    pintar_faixa(painter, &x2_sup, &x2_inf, cor);
}

fn quad(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    (
        u * u * p0.0 + 2.0 * u * t * p1.0 + t * t * p2.0,
        u * u * p0.1 + 2.0 * u * t * p1.1 + t * t * p2.1,
    )
}

fn cubica(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let uu = u * u;
    let tt = t * t;
    (
        uu * u * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + tt * t * p3.0,
        uu * u * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + tt * t * p3.1,
    )
}

fn pintar_faixa(painter: &egui::Painter, sup: &[Pos2], inf: &[Pos2], cor: Color32) {
    let mut malha = Mesh::default();
    for (&a, &b) in sup.iter().zip(inf.iter()) {
        malha.colored_vertex(a, cor);
        malha.colored_vertex(b, cor);
    }
    for i in 0..sup.len().saturating_sub(1) as u32 {
        let base = i * 2;
        malha.add_triangle(base, base + 1, base + 2);
        malha.add_triangle(base + 1, base + 3, base + 2);
    }
    painter.add(malha);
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
