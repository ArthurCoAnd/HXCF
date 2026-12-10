//! US2: o estado acompanha conexões e desconexões sem reiniciar.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comum;

use std::thread;
use std::time::Duration;

use comum::*;
use hxcf_nucleo::{ErroDispositivo, Monitor, transporte_simulado};

#[test]
fn detecta_receptor_conectado_depois() {
    let (t, c) = transporte_simulado();
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, nao_encontrado);
    c.responder("A", true);
    c.definir_entradas(receptor("A"));
    esperar(&m, conectado);
    m.parar();
}

#[test]
fn receptor_removido_volta_a_nao_encontrado_com_aviso() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    c.definir_entradas(vec![]);
    let (_, avisos) = esperar(&m, nao_encontrado);
    assert!(avisos.contains(&ErroDispositivo::Desconectado));
    m.parar();
}

#[test]
fn eventos_de_desligar_e_ligar() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    c.enviar("A", &[0x64, 0x03]);
    esperar(&m, desligado);
    c.enviar("A", &[0x64, 0x01]);
    esperar(&m, conectado);
    thread::sleep(Duration::from_millis(200));
    assert_eq!(
        c.escritas().len(),
        2,
        "uma consulta inicial e uma pelo evento de ligar"
    );
    m.parar();
}

#[test]
fn falha_de_leitura_com_receptor_presente_nao_repete_escrita() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    c.falhar_leitura("A");
    let (_, avisos) = esperar(&m, nao_encontrado);
    assert!(matches!(avisos.as_slice(), [ErroDispositivo::Hid(_)]));
    thread::sleep(Duration::from_millis(200));
    assert_eq!(c.escritas().len(), 1, "não reconsulta o receptor com falha");
    m.parar();
}

#[test]
fn mantem_o_receptor_ativo_quando_outro_aparece() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor_com_serie("A", "SA"));
    c.responder("A", true);
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    let mut entradas = receptor_com_serie("A", "SA");
    entradas.extend(receptor_com_serie("B", "SB"));
    c.responder("B", true);
    c.definir_entradas(entradas);
    let (r, _) = esperar(&m, |r| r.receptores_extras == 1);
    assert_eq!(caminho_do_estado(&r.estado), Some("A"));
    m.parar();
}

#[test]
fn troca_de_receptor_quando_o_ativo_e_removido() {
    let (t, c) = transporte_simulado();
    let mut entradas = receptor_com_serie("A", "SA");
    entradas.extend(receptor_com_serie("B", "SB"));
    c.definir_entradas(entradas);
    c.responder("A", true);
    c.responder("B", true);
    let m = Monitor::iniciar(t, config_rapida());
    let (r, _) = esperar(&m, conectado);
    assert_eq!(caminho_do_estado(&r.estado), Some("A"));
    c.definir_entradas(receptor_com_serie("B", "SB"));
    let (r, _) = esperar(&m, |r| caminho_do_estado(&r.estado) == Some("B"));
    assert!(conectado(&r));
    assert_eq!(r.receptores_extras, 0);
    m.parar();
}

#[test]
fn so_emite_estado_quando_muda() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    assert!(proximo_estado(&m, Duration::from_millis(300)).is_none());
    m.parar();
}

#[test]
fn consulta_periodica_detecta_perda_de_alcance() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    let mut config = config_rapida();
    config.intervalo_consulta_periodica = Some(Duration::from_millis(50));
    let m = Monitor::iniciar(t, config);
    esperar(&m, conectado);
    c.responder("A", false);
    esperar(&m, desligado);
    let escritas = c.escritas().len();
    thread::sleep(Duration::from_millis(300));
    assert_eq!(
        c.escritas().len(),
        escritas,
        "sem consulta periódica fora de Conectado"
    );
    m.parar();
}

#[test]
fn sem_consulta_periodica_por_padrao() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    thread::sleep(Duration::from_millis(300));
    assert_eq!(c.escritas().len(), 1);
    m.parar();
}
