//! Feature 002, US1: nível de bateria no `Retrato` (FR-001, FR-002, FR-006, FR-007, FR-008).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comum;

use std::thread;
use std::time::Duration;

use comum::*;
use hxcf_nucleo::{
    ConfigMonitor, ErroDispositivo, EstadoCarga, EstadoConexao, Monitor, transporte_simulado,
};

fn com_consulta_periodica() -> ConfigMonitor {
    ConfigMonitor {
        intervalo_consulta_periodica: Some(Duration::from_millis(100)),
        ..config_rapida()
    }
}

#[test]
fn primeira_resposta_ja_traz_a_bateria() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    c.definir_resposta("A", mv(3800));
    let m = Monitor::iniciar(t, config_rapida());
    let (r, _) = esperar(&m, conectado);
    assert_eq!(nivel(&r), Some(55));
    assert_eq!(r.bateria.unwrap().carga, EstadoCarga::Descarregando);
    m.parar();
}

#[test]
fn uma_consulta_por_ciclo_e_nenhuma_repetida_apos_falha() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    let m = Monitor::iniciar(t, com_consulta_periodica());
    esperar(&m, conectado);
    thread::sleep(Duration::from_millis(550));
    let escritas = c.escritas();
    assert!(
        escritas.iter().all(|(_, b)| eh_consulta(b)),
        "só a consulta"
    );
    // 1 inicial + ~5 ciclos de 100 ms; nunca mais de uma por ciclo.
    assert!(
        (4..=7).contains(&escritas.len()),
        "{} escritas",
        escritas.len()
    );

    c.falhar_escrita("A");
    esperar(&m, desligado);
    let depois_da_falha = c.escritas().len();
    thread::sleep(Duration::from_millis(400));
    assert_eq!(
        c.escritas().len(),
        depois_da_falha,
        "nada reenviado em Desligado"
    );
    m.parar();
}

#[test]
fn sem_bateria_fora_de_conectado() {
    let (t, c) = transporte_simulado();
    let m = Monitor::iniciar(t, config_rapida());
    let (r, _) = esperar(&m, nao_encontrado);
    assert_eq!(r.bateria, None);

    c.definir_entradas(receptor("A"));
    let (r, _) = esperar(&m, desligado);
    assert_eq!(r.bateria, None, "sem resposta");

    c.responder("A", true);
    c.enviar("A", &[0x64, 0x01]);
    esperar(&m, conectado);
    c.enviar("A", &[0x64, 0x03]);
    let (r, _) = esperar(&m, desligado);
    assert_eq!(r.bateria, None, "evento 64 03");
    m.parar();

    for erro in [
        ErroDispositivo::PermissaoNegada {
            caminho: "B".into(),
        },
        ErroDispositivo::Ocupado {
            caminho: "B".into(),
        },
    ] {
        let (t, c) = transporte_simulado();
        c.definir_entradas(receptor("B"));
        c.falhar_abertura("B", Some(erro));
        let m = Monitor::iniciar(t, config_rapida());
        let (r, _) = esperar(&m, |r| {
            matches!(
                r.estado,
                EstadoConexao::SemPermissao(_) | EstadoConexao::Ocupado(_)
            )
        });
        assert_eq!(r.bateria, None);
        m.parar();
    }
}

#[test]
fn leitura_fora_da_faixa_mantem_o_valor_e_a_conexao() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    c.definir_resposta("A", mv(3800));
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    c.enviar(
        "A",
        &[
            0, 0, 0, 0x0D, 0x50, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ],
    );
    thread::sleep(Duration::from_millis(200));
    // Nenhum retrato novo: estado e bateria iguais.
    assert!(m.eventos().try_recv().is_err());
    m.parar();
}

#[test]
fn resposta_sem_consulta_tambem_atualiza_e_queda_exige_duas_leituras() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    c.definir_resposta("A", mv(3800)); // 55%
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, conectado);
    c.enviar("A", &resposta_status(3790)); // ~51%: primeira abaixo, não muda
    thread::sleep(Duration::from_millis(200));
    assert!(
        m.eventos().try_recv().is_err(),
        "uma leitura isolada não muda"
    );
    c.enviar("A", &resposta_status(3790));
    let (r, _) = esperar(&m, |r| nivel(r).is_some_and(|n| n < 55));
    assert!(conectado(&r));
    m.parar();
}

#[test]
fn reconectar_mostra_a_primeira_leitura_mesmo_se_maior() {
    let (t, c) = transporte_simulado();
    c.definir_entradas(receptor("A"));
    c.responder("A", true);
    c.definir_resposta("A", mv(3700)); // 16%
    let m = Monitor::iniciar(t, config_rapida());
    esperar(&m, |r| nivel(r) == Some(16));
    c.enviar("A", &[0x64, 0x03]);
    esperar(&m, desligado);
    c.definir_resposta("A", mv(3720)); // recuperou em repouso
    c.enviar("A", &[0x64, 0x01]);
    let (r, _) = esperar(&m, conectado);
    assert!(nivel(&r).unwrap() > 16);
    m.parar();
}
