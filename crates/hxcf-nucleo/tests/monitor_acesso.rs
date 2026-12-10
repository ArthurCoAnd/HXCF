//! US3: sem permissão e dispositivo ocupado.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comum;

use std::thread;
use std::time::Duration;

use comum::*;
use hxcf_nucleo::{ErroDispositivo, EstadoConexao, Monitor, transporte_simulado};

fn sem_permissao(caminho: &str) -> Option<ErroDispositivo> {
    Some(ErroDispositivo::PermissaoNegada {
        caminho: caminho.into(),
    })
}

#[test]
fn sem_permissao_nao_escreve() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.falhar_abertura("A", sem_permissao("A"));
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, |r| matches!(r.estado, EstadoConexao::SemPermissao(_)));
    thread::sleep(Duration::from_millis(200));
    assert!(c.escritas().is_empty());
    m.parar();
}

#[test]
fn ocupado_nao_escreve() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.falhar_abertura(
        "A",
        Some(ErroDispositivo::Ocupado {
            caminho: "A".into(),
        }),
    );
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, |r| matches!(r.estado, EstadoConexao::Ocupado(_)));
    thread::sleep(Duration::from_millis(200));
    assert!(c.escritas().is_empty());
    m.parar();
}

#[test]
fn conecta_quando_o_acesso_e_liberado() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    c.falhar_abertura("A", sem_permissao("A"));
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, |r| matches!(r.estado, EstadoConexao::SemPermissao(_)));
    c.falhar_abertura("A", None);
    esperar(&m, conectado);
    m.parar();
}

#[test]
fn sem_permissao_so_vira_ativo_se_nenhum_outro_abrir() {
    let (t, c) = transporte_simulado();
    let mut entradas = receptor_com_serie("A", "SA");
    entradas.extend(receptor_com_serie("B", "SB"));
    c.definir_entradas(entradas);
    c.falhar_abertura("A", sem_permissao("A"));
    let m = Monitor::iniciar(t, config_rapida());
    let (r, _) = esperar(&m, desligado);
    assert_eq!(caminho_do_estado(&r.estado), Some("B"));
    assert_eq!(r.receptores_extras, 1);
    m.parar();
}
