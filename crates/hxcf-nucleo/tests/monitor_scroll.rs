use std::time::Duration;

use hxcf_nucleo::{
    DisponibilidadeScroll, ErroScroll, EstadoScroll, EventoScroll, ModoScroll, MonitorScroll,
    MotivoIndisponibilidadeScroll, bloqueador_scroll_simulado,
};

fn proximo_evento(monitor: &MonitorScroll) -> EventoScroll {
    match monitor.eventos().recv_timeout(Duration::from_secs(2)) {
        Ok(evento) => evento,
        Err(err) => panic!("evento esperado do MonitorScroll: {err}"),
    }
}

#[test]
fn habilita_e_desabilita_scroll_manualmente_quando_conectado() {
    let (bloqueador, alavanca) = bloqueador_scroll_simulado();
    let monitor = MonitorScroll::iniciar(bloqueador, true, false);
    let controle = monitor.controle();

    controle.atualizar_conexao(true);
    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Atualizado(EstadoScroll {
            desabilitado: false,
            modo: ModoScroll::PeloAplicativo,
        })
    );

    controle.definir_desabilitado(true);
    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Atualizado(EstadoScroll {
            desabilitado: true,
            modo: ModoScroll::PeloAplicativo,
        })
    );
    assert!(alavanca.ultimo_desabilitado());

    controle.definir_desabilitado(false);
    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Atualizado(EstadoScroll {
            desabilitado: false,
            modo: ModoScroll::PeloAplicativo,
        })
    );
    assert!(!alavanca.ultimo_desabilitado());
}

#[test]
fn fora_de_conectado_emite_desabilitado_e_ignora_alteracoes() {
    let (bloqueador, alavanca) = bloqueador_scroll_simulado();
    let monitor = MonitorScroll::iniciar(bloqueador, true, false);
    let controle = monitor.controle();

    controle.definir_desabilitado(true);
    controle.atualizar_conexao(true);
    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Atualizado(EstadoScroll {
            desabilitado: true,
            modo: ModoScroll::PeloAplicativo,
        })
    );

    controle.atualizar_conexao(false);
    assert_eq!(proximo_evento(&monitor), EventoScroll::Desabilitado);
    assert!(!alavanca.ultimo_desabilitado());
}

#[test]
fn plataforma_indisponivel_emite_indisponivel() {
    let (bloqueador, alavanca) = bloqueador_scroll_simulado();
    alavanca.definir_disponibilidade(DisponibilidadeScroll::Indisponivel(
        MotivoIndisponibilidadeScroll::PlataformaSemSuporte,
    ));
    let monitor = MonitorScroll::iniciar(bloqueador, true, true);
    let controle = monitor.controle();

    controle.atualizar_conexao(true);
    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Indisponivel(MotivoIndisponibilidadeScroll::PlataformaSemSuporte)
    );
    assert!(alavanca.chamadas().is_empty());
}

#[test]
fn falha_ao_aplicar_reverte_estado_e_nao_repete_escrita() {
    let (bloqueador, alavanca) = bloqueador_scroll_simulado();
    let monitor = MonitorScroll::iniciar(bloqueador, true, false);
    let controle = monitor.controle();

    controle.atualizar_conexao(true);
    let _ = proximo_evento(&monitor);

    alavanca.definir_erro_ao_aplicar(Some(ErroScroll::SemPermissao));
    controle.definir_desabilitado(true);

    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Erro(ErroScroll::SemPermissao)
    );
    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Atualizado(EstadoScroll {
            desabilitado: false,
            modo: ModoScroll::PeloAplicativo,
        })
    );
    // Apenas 1 tentativa, sem retry em loop.
    assert_eq!(alavanca.chamadas(), vec![true]);
}

#[test]
fn reconexao_reaplica_preferencia_uma_vez_e_desativar_experimental_preserva_escolha() {
    let (bloqueador, alavanca) = bloqueador_scroll_simulado();
    let monitor = MonitorScroll::iniciar(bloqueador, true, true);
    let controle = monitor.controle();

    controle.atualizar_conexao(true);
    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Atualizado(EstadoScroll {
            desabilitado: true,
            modo: ModoScroll::PeloAplicativo,
        })
    );

    // Desconectar libera o bloqueio.
    controle.atualizar_conexao(false);
    assert_eq!(proximo_evento(&monitor), EventoScroll::Desabilitado);
    assert!(!alavanca.ultimo_desabilitado());

    // Reconectar reaplica automaticamente.
    controle.atualizar_conexao(true);
    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Atualizado(EstadoScroll {
            desabilitado: true,
            modo: ModoScroll::PeloAplicativo,
        })
    );
    assert!(alavanca.ultimo_desabilitado());

    // Desativar experimental libera imediatamente, mas preserva a preferência.
    controle.definir_experimental(false);
    assert_eq!(proximo_evento(&monitor), EventoScroll::Desabilitado);
    assert!(!alavanca.ultimo_desabilitado());

    // Reativar experimental restaura o bloqueio automaticamente.
    controle.definir_experimental(true);
    assert_eq!(
        proximo_evento(&monitor),
        EventoScroll::Atualizado(EstadoScroll {
            desabilitado: true,
            modo: ModoScroll::PeloAplicativo,
        })
    );
    assert!(alavanca.ultimo_desabilitado());

    // Encerrar libera o bloqueio antes de terminar.
    controle.encerrar();
    assert!(!alavanca.ultimo_desabilitado());
}
