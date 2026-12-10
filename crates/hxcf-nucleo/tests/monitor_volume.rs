//! Testes de integração do `MonitorVolume` usando `ControleAudioSimulado` (sem hardware).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use hxcf_nucleo::{
    ErroAudio, EstadoVolume, EventoAudio, MonitorVolume, NivelVolume, controle_audio_simulado,
};

fn estado(pct: u8, silenciado: bool) -> EstadoVolume {
    EstadoVolume {
        nivel: NivelVolume::limitar(pct),
        silenciado,
    }
}

fn esperar_evento(
    monitor: &MonitorVolume,
    predicado: impl Fn(&EventoAudio) -> bool,
) -> EventoAudio {
    let limite = Instant::now() + Duration::from_secs(3);
    loop {
        let resta = limite
            .checked_duration_since(Instant::now())
            .expect("tempo limite esperando evento de áudio");
        let ev = monitor
            .eventos()
            .recv_timeout(resta)
            .expect("canal de áudio fechou");
        if predicado(&ev) {
            return ev;
        }
    }
}

#[test]
fn abrir_e_conectar_fazem_apenas_leitura_sem_alterar_volume() {
    let (controle, alavanca) = controle_audio_simulado(Ok(estado(50, false)));
    let monitor = MonitorVolume::iniciar(controle);

    let ev = esperar_evento(&monitor, |e| matches!(e, EventoAudio::Desabilitado));
    assert_eq!(ev, EventoAudio::Desabilitado);

    monitor.atualizar_conexao(true);
    let ev = esperar_evento(&monitor, |e| matches!(e, EventoAudio::Atualizado(_)));
    assert_eq!(ev, EventoAudio::Atualizado(estado(50, false)));
    assert!(
        alavanca.escritas().is_empty(),
        "FR-007: nenhuma escrita ao conectar"
    );

    monitor.parar();
}

#[test]
fn ajuste_em_passos_de_1_e_desabilitacao_fora_de_conectado() {
    let (controle, alavanca) = controle_audio_simulado(Ok(estado(50, false)));
    let monitor = MonitorVolume::iniciar(controle);
    monitor.atualizar_conexao(true);
    let _ = esperar_evento(&monitor, |e| matches!(e, EventoAudio::Atualizado(_)));

    monitor.definir_nivel(NivelVolume::limitar(20));
    let ev = esperar_evento(&monitor, |e| {
        *e == EventoAudio::Atualizado(estado(20, false))
    });
    assert_eq!(ev, EventoAudio::Atualizado(estado(20, false)));

    monitor.atualizar_conexao(false);
    let ev = esperar_evento(&monitor, |e| matches!(e, EventoAudio::Desabilitado));
    assert_eq!(ev, EventoAudio::Desabilitado);

    // Ignorado quando não está conectado (FR-005).
    monitor.definir_nivel(NivelVolume::limitar(80));
    std::thread::sleep(Duration::from_millis(80));
    assert_eq!(alavanca.escritas(), vec![estado(20, false)]);

    monitor.parar();
}

#[test]
fn saida_indisponivel_e_falha_de_escrita_reverte_sem_repetir() {
    let (controle, alavanca) = controle_audio_simulado(Err(ErroAudio::Indisponivel));
    let monitor = MonitorVolume::iniciar(controle);
    monitor.atualizar_conexao(true);

    let ev = esperar_evento(&monitor, |e| matches!(e, EventoAudio::Indisponivel));
    assert_eq!(ev, EventoAudio::Indisponivel);

    // Saída volta a ficar disponível em 40%.
    alavanca.definir_externo(Ok(estado(40, false)));
    let ev = esperar_evento(&monitor, |e| {
        *e == EventoAudio::Atualizado(estado(40, false))
    });
    assert_eq!(ev, EventoAudio::Atualizado(estado(40, false)));

    // Falha de escrita emite Erro e reverte ao último estado conhecido (40%) sem retry (FR-008).
    alavanca.programar_erro_escrita(Some(ErroAudio::FalhaEscrita("erro simulado".into())));
    monitor.definir_nivel(NivelVolume::limitar(75));

    let ev_erro = esperar_evento(&monitor, |e| matches!(e, EventoAudio::Erro(_)));
    assert!(matches!(
        ev_erro,
        EventoAudio::Erro(ErroAudio::FalhaEscrita(_))
    ));
    let ev_reversao = esperar_evento(&monitor, |e| {
        *e == EventoAudio::Atualizado(estado(40, false))
    });
    assert_eq!(ev_reversao, EventoAudio::Atualizado(estado(40, false)));

    std::thread::sleep(Duration::from_millis(80));
    assert_eq!(alavanca.escritas(), vec![estado(75, false)]);

    monitor.parar();
}

#[test]
fn silenciar_reativar_e_mover_slider_seguem_fr003_e_fr008() {
    let (controle, alavanca) = controle_audio_simulado(Ok(estado(60, false)));
    let monitor = MonitorVolume::iniciar(controle);
    monitor.atualizar_conexao(true);
    let _ = esperar_evento(&monitor, |e| {
        *e == EventoAudio::Atualizado(estado(60, false))
    });

    monitor.definir_silenciado(true);
    assert_eq!(
        esperar_evento(&monitor, |e| *e
            == EventoAudio::Atualizado(estado(60, true))),
        EventoAudio::Atualizado(estado(60, true))
    );

    // Reativar restaura 60%.
    monitor.definir_silenciado(false);
    assert_eq!(
        esperar_evento(&monitor, |e| *e
            == EventoAudio::Atualizado(estado(60, false))),
        EventoAudio::Atualizado(estado(60, false))
    );

    // Silenciar e mover para 35% reativa automaticamente em 35%.
    monitor.definir_silenciado(true);
    let _ = esperar_evento(&monitor, |e| {
        *e == EventoAudio::Atualizado(estado(60, true))
    });
    monitor.definir_nivel(NivelVolume::limitar(35));
    assert_eq!(
        esperar_evento(&monitor, |e| *e
            == EventoAudio::Atualizado(estado(35, false))),
        EventoAudio::Atualizado(estado(35, false))
    );

    // Ajustar para 0% não ativa mudo automaticamente.
    monitor.definir_nivel(NivelVolume::MINIMO);
    assert_eq!(
        esperar_evento(&monitor, |e| *e
            == EventoAudio::Atualizado(estado(0, false))),
        EventoAudio::Atualizado(estado(0, false))
    );

    // Falha ao silenciar emite Erro e reverte sem repetir.
    alavanca.programar_erro_escrita(Some(ErroAudio::FalhaEscrita("mudo falhou".into())));
    monitor.definir_silenciado(true);
    assert!(matches!(
        esperar_evento(&monitor, |e| matches!(e, EventoAudio::Erro(_))),
        EventoAudio::Erro(ErroAudio::FalhaEscrita(_))
    ));
    assert_eq!(
        esperar_evento(&monitor, |e| *e
            == EventoAudio::Atualizado(estado(0, false))),
        EventoAudio::Atualizado(estado(0, false))
    );

    std::thread::sleep(Duration::from_millis(80));
    assert_eq!(
        alavanca.escritas(),
        vec![
            estado(60, true),
            estado(60, false),
            estado(60, true),
            estado(35, false),
            estado(0, false),
            estado(0, true),
        ]
    );

    monitor.parar();
}

#[test]
fn sincroniza_mudancas_externas_sem_reescrever_no_so() {
    let (controle, alavanca) = controle_audio_simulado(Ok(estado(50, false)));
    let monitor = MonitorVolume::iniciar(controle);
    monitor.atualizar_conexao(true);
    let _ = esperar_evento(&monitor, |e| {
        *e == EventoAudio::Atualizado(estado(50, false))
    });

    // Simula giro da roda física do headset ou ajuste pelo mixer do sistema.
    alavanca.definir_externo(Ok(estado(54, false)));
    assert_eq!(
        esperar_evento(&monitor, |e| *e
            == EventoAudio::Atualizado(estado(54, false))),
        EventoAudio::Atualizado(estado(54, false))
    );

    alavanca.definir_externo(Ok(estado(54, true)));
    assert_eq!(
        esperar_evento(&monitor, |e| *e
            == EventoAudio::Atualizado(estado(54, true))),
        EventoAudio::Atualizado(estado(54, true))
    );

    // Desativação externa da saída de áudio emite Indisponivel; reativação volta a Atualizado.
    alavanca.definir_externo(Err(ErroAudio::Indisponivel));
    assert_eq!(
        esperar_evento(&monitor, |e| matches!(e, EventoAudio::Indisponivel)),
        EventoAudio::Indisponivel
    );

    alavanca.definir_externo(Ok(estado(48, false)));
    assert_eq!(
        esperar_evento(&monitor, |e| *e
            == EventoAudio::Atualizado(estado(48, false))),
        EventoAudio::Atualizado(estado(48, false))
    );

    assert!(
        alavanca.escritas().is_empty(),
        "mudanças externas não devem gerar escritas de retorno"
    );

    monitor.parar();
}
