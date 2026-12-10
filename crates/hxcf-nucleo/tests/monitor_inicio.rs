//! US1: estado correto ao abrir o aplicativo.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comum;

use std::thread;
use std::time::{Duration, Instant};

use comum::*;
use hxcf_nucleo::{
    ConfigMonitor, EstadoConexao, EventoConexao, Modelo, Monitor, transporte_simulado,
};

const DOIS_SEGUNDOS: Duration = Duration::from_secs(2);

#[test]
fn sem_receptor_mostra_nao_encontrado_em_ate_2s() {
    let (t, _c) = transporte_simulado();
    let m = Monitor::iniciar(t, ConfigMonitor::default());
    let r = proximo_estado(&m, DOIS_SEGUNDOS).expect("estado inicial em até 2 s");
    assert!(nao_encontrado(&r));
    m.parar();
}

#[test]
fn headset_respondendo_mostra_conectado_em_ate_2s() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    let inicio = Instant::now();
    let m = Monitor::iniciar(t, ConfigMonitor::default());
    let r = proximo_estado(&m, DOIS_SEGUNDOS).expect("estado inicial em até 2 s");
    assert!(inicio.elapsed() <= DOIS_SEGUNDOS);
    match r.estado {
        EstadoConexao::Conectado(d) => assert_eq!(d.modelo, Modelo::CloudFlightAntigo),
        outro => panic!("esperava Conectado, veio {outro:?}"),
    }
    thread::sleep(Duration::from_millis(300));
    let escritas = c.escritas();
    assert_eq!(escritas.len(), 1, "exatamente uma consulta");
    assert!(eh_consulta(&escritas[0].1));
    m.parar();
}

#[test]
fn headset_sem_resposta_mostra_desligado_em_ate_2s() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    let inicio = Instant::now();
    let m = Monitor::iniciar(t, ConfigMonitor::default());
    let r = proximo_estado(&m, DOIS_SEGUNDOS).expect("estado inicial em até 2 s");
    assert!(inicio.elapsed() <= DOIS_SEGUNDOS);
    assert!(desligado(&r));
    m.parar();
}

#[test]
fn outro_modelo_hyperx_e_ignorado() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(vec![entrada("X", 0x16DF, 0xFF53, 0x0303, None)]);
    let m = Monitor::iniciar(t, config_rapida());
    assert!(nao_encontrado(&proximo_estado(&m, DOIS_SEGUNDOS).unwrap()));
    thread::sleep(Duration::from_millis(100));
    assert!(
        c.aberturas().is_empty(),
        "não abre dispositivos não suportados"
    );
    m.parar();
}

#[test]
fn falha_de_escrita_avisa_mostra_desligado_e_nao_repete() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.falhar_escrita("A");
    let m = Monitor::iniciar(t, config_rapida());
    let primeiro = m.eventos().recv_timeout(DOIS_SEGUNDOS).unwrap();
    assert!(matches!(primeiro, EventoConexao::Aviso(_)));
    assert!(desligado(&proximo_estado(&m, DOIS_SEGUNDOS).unwrap()));
    thread::sleep(Duration::from_millis(300));
    assert_eq!(c.escritas().len(), 1, "nenhuma escrita depois da falha");
    m.parar();
}
