//! Feature 002, US2: carregando, "100%, sem carregar" e a flag "Carga completa" (FR-003).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comum;

use std::time::Duration;

use comum::*;
use hxcf_nucleo::{ConfigMonitor, EstadoCarga, Monitor, Retrato, transporte_simulado};

fn carga(r: &Retrato) -> Option<EstadoCarga> {
    r.bateria.map(|b| b.carga)
}

fn iniciar(carga_completa_experimental: bool) -> (Monitor, hxcf_nucleo::ControleSimulado) {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    c.definir_resposta("A", mv(3800));
    let m = Monitor::iniciar(
        t,
        ConfigMonitor {
            intervalo_consulta_periodica: Some(Duration::from_millis(50)),
            carga_completa_experimental,
            ..config_rapida()
        },
    );
    esperar(&m, |r| nivel(r) == Some(55));
    (m, c)
}

#[test]
fn carregando_aparece_no_proximo_ciclo_sem_numero() {
    let (m, c) = iniciar(false);
    c.definir_resposta("A", mv(0x100C));
    let (r, _) = esperar(&m, |r| carga(r) == Some(EstadoCarga::Carregando));
    assert_eq!(nivel(&r), None);
    m.parar();
}

#[test]
fn cheio_sem_carregar_sem_flag_e_100_por_cento_e_nunca_completo() {
    let (m, c) = iniciar(false);
    c.definir_resposta("A", mv(0x100C));
    esperar(&m, |r| carga(r) == Some(EstadoCarga::Carregando));
    c.definir_resposta("A", mv(0x1005));
    let (r, _) = esperar(&m, |r| carga(r) != Some(EstadoCarga::Carregando));
    assert_eq!(carga(&r), Some(EstadoCarga::Descarregando));
    assert_eq!(nivel(&r), Some(100));
    m.parar();
}

#[test]
fn cheio_sem_carregar_com_flag_e_completo() {
    let (m, c) = iniciar(true);
    c.definir_resposta("A", mv(0x100C));
    esperar(&m, |r| carga(r) == Some(EstadoCarga::Carregando));
    c.definir_resposta("A", mv(0x1005));
    let (r, _) = esperar(&m, |r| carga(r) == Some(EstadoCarga::Completo));
    assert_eq!(nivel(&r), Some(100));
    m.parar();
}

#[test]
fn fim_da_carga_mostra_o_nivel_direto() {
    let (m, c) = iniciar(false);
    c.definir_resposta("A", mv(0x100C));
    esperar(&m, |r| carga(r) == Some(EstadoCarga::Carregando));
    c.definir_resposta("A", mv(0x0F80)); // 3968 mV
    let (r, _) = esperar(&m, |r| carga(r) == Some(EstadoCarga::Descarregando));
    assert!(nivel(&r).unwrap() >= 95);
    m.parar();
}
