//! US1: agrupamento de coleções e escolha do receptor ativo (research R4, R14).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comum;

use std::thread;
use std::time::Duration;

use comum::*;
use hxcf_nucleo::{Monitor, transporte_simulado};

#[test]
fn colecoes_do_mesmo_receptor_contam_como_um() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(vec![
        entrada("A-status", PID_ANTIGO, 0xFF53, 0x0303, Some("S1")),
        entrada("A-eventos", PID_ANTIGO, 0xFFC0, 0x0001, Some("S1")),
        entrada("A-consumo", PID_ANTIGO, 0x000C, 0x0001, Some("S1")),
    ]);
    c.responder("A-status", true);
    let m = Monitor::iniciar(t, config_rapida());
    let (r, _) = esperar(&m, conectado);
    assert_eq!(r.receptores_extras, 0);
    // Os eventos chegam pela coleção própria.
    c.enviar("A-eventos", &[0x64, 0x03]);
    esperar(&m, desligado);
    m.parar();
}

/// Regressão: o PID 0x1723 não tem `FF53`; o status fica em `FF90/0303` (coleções vistas em
/// hardware no Windows, 2026-12-09).
#[test]
fn receptor_novo_usa_a_colecao_ff90() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(vec![
        entrada("Col01", PID_NOVO, 0x000C, 0x0001, None),
        entrada("Col02", PID_NOVO, 0xFFC0, 0x0001, None),
        entrada("Col03", PID_NOVO, 0xFF90, 0x0303, None),
        entrada("Col04", PID_NOVO, 0xFF00, 0x0001, None),
    ]);
    c.responder("Col03", true);
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    let escritas: Vec<_> = c
        .escritas()
        .into_iter()
        .map(|(caminho, _)| caminho)
        .collect();
    assert_eq!(escritas, vec!["Col03"]);
    c.enviar("Col02", &[0x64, 0x03]);
    esperar(&m, desligado);
    m.parar();
}

#[test]
fn mesmo_caminho_abre_um_so_canal() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    assert_eq!(c.aberturas(), vec!["A".to_string()]);
    c.enviar("A", &[0x64, 0x03]);
    esperar(&m, desligado);
    m.parar();
}

#[test]
fn prefere_o_receptor_cujo_headset_responde() {
    let (t, c) = transporte_simulado();
    let mut entradas = receptor_com_serie("A", "SA");
    entradas.extend(receptor_com_serie("B", "SB"));
    c.definir_entradas(entradas);
    c.responder("B", true);
    let m = Monitor::iniciar(t, config_rapida());
    let (r, _) = esperar(&m, conectado);
    assert_eq!(caminho_do_estado(&r.estado), Some("B"));
    assert_eq!(r.receptores_extras, 1);
    thread::sleep(Duration::from_millis(300));
    let escritas: Vec<_> = c
        .escritas()
        .into_iter()
        .map(|(caminho, _)| caminho)
        .collect();
    assert_eq!(
        escritas,
        vec!["A", "B"],
        "o não escolhido não recebe mais escritas"
    );
    m.parar();
}

#[test]
fn nenhum_responde_usa_o_primeiro() {
    let (t, c) = transporte_simulado();
    let mut entradas = receptor_com_serie("A", "SA");
    entradas.extend(receptor_com_serie("B", "SB"));
    c.definir_entradas(entradas);
    let m = Monitor::iniciar(t, config_rapida());
    let (r, _) = esperar(&m, desligado);
    assert_eq!(caminho_do_estado(&r.estado), Some("A"));
    assert_eq!(r.receptores_extras, 1);
    m.parar();
}
