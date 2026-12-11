//! Ícone na bandeja: cor e dica conforme o estado; menu "Abrir HXCF" / "Sair".
//! No Windows vive na thread principal (o laço do eframe processa as mensagens); no Linux,
//! numa thread GTK própria (research R11).

use std::sync::Arc;

use hxcf_nucleo::ControleMonitorScroll;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::mensagens::{self, Tom};
use crate::{Compartilhado, tema};

const LADO_ICONE: u32 = 32;

/// Círculo na cor do estado (tokens do tema escuro, legíveis nas duas bandejas).
fn icone(tom: Tom) -> Option<Icon> {
    let [r, g, b, _] = tema::ESCURO.cor(tom).to_array();
    let centro = (LADO_ICONE as f32 - 1.0) / 2.0;
    let raio = LADO_ICONE as f32 / 2.0 - 2.0;
    let mut rgba = Vec::with_capacity((LADO_ICONE * LADO_ICONE * 4) as usize);
    for y in 0..LADO_ICONE {
        for x in 0..LADO_ICONE {
            let d = ((x as f32 - centro).powi(2) + (y as f32 - centro).powi(2)).sqrt();
            // Borda suavizada de 1 px.
            let a = ((raio - d + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    Icon::from_rgba(rgba, LADO_ICONE, LADO_ICONE).ok()
}

fn construir(
    compartilhado: &Arc<Compartilhado>,
    controle_scroll: &ControleMonitorScroll,
) -> Option<TrayIcon> {
    let abrir = MenuItem::new("Abrir HXCF", true, None);
    let sair = MenuItem::new("Sair", true, None);
    let menu = Menu::new();
    menu.append(&abrir).ok()?;
    menu.append(&sair).ok()?;
    let (id_abrir, id_sair) = (abrir.id().clone(), sair.id().clone());

    let pedir_janela = {
        let c = compartilhado.clone();
        move || {
            c.estado().abrir_janela = true;
            c.acordar();
        }
    };
    let pedir_pelo_menu = pedir_janela.clone();
    let controle_scroll = controle_scroll.clone();
    let _ = MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        if e.id == id_abrir {
            pedir_pelo_menu();
        } else if e.id == id_sair {
            controle_scroll.encerrar();
            std::process::exit(0);
        }
    })));
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = e
        {
            pedir_janela();
        }
    }));

    let a = mensagens::apresentar(None);
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip(&a.titulo)
        .with_icon(icone(a.tom)?)
        .build()
        .ok()
}

/// Aplica o estado atual ao ícone se ele mudou desde a última vez.
fn atualizar(icone_bandeja: &TrayIcon, compartilhado: &Compartilhado, versao: &mut Option<u64>) {
    let (tom, titulo) = {
        let e = compartilhado.estado();
        if *versao == Some(e.versao) {
            return;
        }
        *versao = Some(e.versao);
        let a = mensagens::apresentar(e.retrato.as_ref().map(|r| &r.estado));
        (a.tom, a.titulo)
    };
    let _ = icone_bandeja.set_icon(icone(tom));
    let _ = icone_bandeja.set_tooltip(Some(titulo));
}

#[cfg(not(target_os = "linux"))]
pub struct Bandeja {
    icone: TrayIcon,
    versao: Option<u64>,
}

#[cfg(not(target_os = "linux"))]
impl Bandeja {
    pub fn atualizar(&mut self, compartilhado: &Compartilhado) {
        atualizar(&self.icone, compartilhado, &mut self.versao);
    }
}

#[cfg(not(target_os = "linux"))]
pub fn criar(
    compartilhado: Arc<Compartilhado>,
    controle_scroll: ControleMonitorScroll,
) -> Option<Bandeja> {
    construir(&compartilhado, &controle_scroll).map(|icone| Bandeja {
        icone,
        versao: None,
    })
}

/// No Linux o ícone é atualizado pela própria thread GTK.
#[cfg(target_os = "linux")]
pub struct Bandeja;

#[cfg(target_os = "linux")]
impl Bandeja {
    pub fn atualizar(&mut self, _compartilhado: &Compartilhado) {}
}

#[cfg(target_os = "linux")]
pub fn criar(
    compartilhado: Arc<Compartilhado>,
    controle_scroll: ControleMonitorScroll,
) -> Option<Bandeja> {
    use std::sync::mpsc;
    use std::time::Duration;

    let (pronto, criada) = mpsc::channel();
    std::thread::spawn(move || {
        if gtk::init().is_err() {
            let _ = pronto.send(false);
            return;
        }
        let Some(icone_bandeja) = construir(&compartilhado, &controle_scroll) else {
            let _ = pronto.send(false);
            return;
        };
        let _ = pronto.send(true);
        let mut versao = None;
        gtk::glib::timeout_add_local(Duration::from_millis(250), move || {
            atualizar(&icone_bandeja, &compartilhado, &mut versao);
            gtk::glib::ControlFlow::Continue
        });
        gtk::main();
    });
    criada.recv().unwrap_or(false).then_some(Bandeja)
}
