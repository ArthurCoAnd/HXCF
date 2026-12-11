//! Testes com o headset real. Rode com o receptor conectado e o headset ligado:
//!
//! ```text
//! cargo test -p hxcf-nucleo --test hardware -- --ignored --nocapture --test-threads=1
//! ```
//!
//! Registre na descrição do PR o SO, o PID e a saída de `lista_colecoes_do_receptor`
//! (confirma research R3/R4 da 001) e, da feature 002, os bytes 3–4, os milivolts e o nível
//! exibido (research R2–R4 da 002). `--test-threads=1`: todos abrem o mesmo receptor.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use hxcf_nucleo::{
    BloqueadorScroll, BloqueadorScrollSistema, ConfigMonitor, ControleAudio, ControleAudioSistema,
    EstadoConexao, EventoConexao, Monitor, Transporte, TransporteHidapi,
};

#[test]
#[ignore = "exige o receptor do HyperX Cloud Flight"]
fn lista_colecoes_do_receptor() {
    let mut t = TransporteHidapi::novo().unwrap();
    let entradas: Vec<_> = t
        .enumerar()
        .unwrap()
        .into_iter()
        .filter(|e| e.vid == 0x0951)
        .collect();
    for e in &entradas {
        println!(
            "PID {:04X} página {:04X} uso {:04X} série {:?} caminho {}",
            e.pid, e.pagina_uso, e.uso, e.numero_serie, e.caminho
        );
    }
    assert!(!entradas.is_empty(), "nenhum dispositivo HyperX encontrado");
}

#[test]
#[ignore = "exige o receptor e o headset ligado"]
fn headset_ligado_aparece_conectado_em_ate_2s() {
    let inicio = Instant::now();
    let m = Monitor::iniciar(TransporteHidapi::novo().unwrap(), ConfigMonitor::default());
    loop {
        match m.eventos().recv_timeout(Duration::from_secs(2)).unwrap() {
            EventoConexao::Estado(r) => {
                println!("{r:?} em {:?}", inicio.elapsed());
                assert!(matches!(r.estado, EstadoConexao::Conectado(_)));
                assert!(inicio.elapsed() <= Duration::from_secs(2));
                break;
            }
            EventoConexao::Aviso(e) => println!("aviso: {e}"),
        }
    }
    m.parar();
}

/// Feature 002: bytes 3–4 da resposta real (research R2–R4). Única escrita: a consulta de status
/// documentada, igual a `CONSULTA_STATUS` em `src/constantes.rs` (fontes S1, S2, S3).
#[test]
#[ignore = "exige o receptor e o headset ligado"]
fn resposta_de_status_traz_a_tensao_da_bateria() {
    let mut t = TransporteHidapi::novo().unwrap();
    let status = t
        .enumerar()
        .unwrap()
        .into_iter()
        .find(|e| e.vid == 0x0951 && [0xFF53, 0xFF90].contains(&e.pagina_uso) && e.uso == 0x0303)
        .expect("coleção de status do receptor não encontrada");
    let mut canal = t.abrir(&status.caminho).unwrap();
    let mut consulta = [0u8; 20];
    consulta[..3].copy_from_slice(&[0x21, 0xFF, 0x05]);
    canal.escrever(&consulta).unwrap();
    let limite = Instant::now() + Duration::from_secs(1);
    let resposta = loop {
        let resta = limite
            .checked_duration_since(Instant::now())
            .expect("sem resposta em 1 s");
        if let Some(b) = canal.ler(resta).unwrap()
            && (b.len() == 15 || b.len() == 20)
        {
            break b;
        }
    };
    let mv = u16::from_be_bytes([resposta[3], resposta[4]]);
    println!(
        "bytes 3–4: {:02X} {:02X} = {mv} mV ({} bytes)",
        resposta[3],
        resposta[4],
        resposta.len()
    );
}

#[test]
#[ignore = "exige o receptor e o headset ligado"]
fn monitor_mostra_nivel_de_bateria_entre_0_e_100() {
    let config = ConfigMonitor {
        intervalo_consulta_periodica: Some(Duration::from_secs(5)),
        ..ConfigMonitor::default()
    };
    let m = Monitor::iniciar(TransporteHidapi::novo().unwrap(), config);
    let fim = Instant::now() + Duration::from_secs(3);
    loop {
        let resta = fim
            .checked_duration_since(Instant::now())
            .expect("sem Conectado em 3 s");
        if let EventoConexao::Estado(r) = m.eventos().recv_timeout(resta).unwrap()
            && matches!(r.estado, EstadoConexao::Conectado(_))
        {
            println!("bateria: {:?}", r.bateria);
            let bateria = r.bateria.expect("Conectado sem bateria");
            assert!(bateria.nivel.is_none_or(|n| n.valor() <= 100));
            break;
        }
    }
    m.parar();
}

/// T030 (research R5): só lê, por 2 min, **todas** as coleções do receptor (no PID `0x1723` os
/// eventos podem não vir pela `FFC0`) e imprime cada relatório. Nenhuma escrita.
/// Durante a execução: desligue o headset pelo botão, ligue de novo e afaste-o até perder o sinal.
/// `64 03` ao sair de alcance → a consulta periódica pode ficar desligada (`None`).
#[test]
#[ignore = "exige o receptor e alguém operando o headset por 2 min"]
fn observa_eventos_de_energia_por_2_minutos() {
    let mut t = TransporteHidapi::novo().unwrap();
    let entradas: Vec<_> = t
        .enumerar()
        .unwrap()
        .into_iter()
        .filter(|e| e.vid == 0x0951)
        .collect();
    let mut canais: Vec<_> = entradas
        .iter()
        .filter_map(|e| {
            let nome = format!("{:04X}/{:04X}", e.pagina_uso, e.uso);
            t.abrir(&e.caminho).ok().map(|c| (nome, c))
        })
        .collect();
    assert!(!canais.is_empty(), "nenhuma coleção do receptor abriu");
    let nomes: Vec<_> = canais.iter().map(|(n, _)| n.clone()).collect();
    println!("ouvindo {nomes:?} por 2 min");
    let inicio = Instant::now();
    while inicio.elapsed() < Duration::from_secs(120) {
        for (nome, canal) in &mut canais {
            if let Ok(Some(b)) = canal.ler(Duration::from_millis(20)) {
                let hex: Vec<String> = b.iter().map(|x| format!("{x:02X}")).collect();
                let s = inicio.elapsed().as_secs_f32();
                println!("{s:>6.1} s {nome}: {}", hex.join(" "));
            }
        }
    }
}

/// Sonda da 001 para o PID `0x1723`, que não tem a coleção `FF53/0303` (research R4 da 002,
/// "Achado em hardware"). Envia a consulta de status documentada (`21 FF 05`, fontes S1, S2, S3)
/// **uma única vez** à coleção `FF90/0303` e imprime, por 2 s, todo relatório recebido nela e na
/// coleção de eventos `FFC0`: no Windows a resposta pode chegar por outra coleção.
/// Resultado registrado na research R4 da 001 (resposta de 20 bytes em `FF90`).
#[test]
#[ignore = "exige o receptor 0x1723 e o headset ligado; escreve uma vez na coleção FF90"]
fn sonda_colecao_ff90_do_receptor_novo() {
    let mut t = TransporteHidapi::novo().unwrap();
    let entradas = t.enumerar().unwrap();
    let achar = |pagina: u16, uso: u16| {
        entradas
            .iter()
            .find(|e| e.vid == 0x0951 && e.pid == 0x1723 && e.pagina_uso == pagina && e.uso == uso)
            .map(|e| e.caminho.clone())
    };
    let status = achar(0xFF90, 0x0303).expect("coleção FF90/0303 do PID 1723 não encontrada");
    let mut canal_status = t.abrir(&status).unwrap();
    let mut canal_eventos = achar(0xFFC0, 0x0001).map(|c| t.abrir(&c).unwrap());

    let mut consulta = [0u8; 20];
    consulta[..3].copy_from_slice(&[0x21, 0xFF, 0x05]);
    canal_status.escrever(&consulta).unwrap();
    println!("consulta enviada a FF90/0303");

    let fim = Instant::now() + Duration::from_secs(2);
    let mut recebidos = 0;
    while Instant::now() < fim {
        let espera = Duration::from_millis(50);
        let lidos = [
            ("FF90", canal_status.ler(espera).unwrap()),
            (
                "FFC0",
                match canal_eventos.as_mut() {
                    Some(c) => c.ler(espera).unwrap(),
                    None => None,
                },
            ),
        ];
        for (colecao, bytes) in lidos {
            if let Some(b) = bytes {
                recebidos += 1;
                let hex: Vec<String> = b.iter().map(|x| format!("{x:02X}")).collect();
                println!("{colecao} ({} bytes): {}", b.len(), hex.join(" "));
                if b.len() == 15 || b.len() == 20 {
                    let mv = u16::from_be_bytes([b[3], b[4]]);
                    println!("  bytes 3–4 = {mv} mV");
                }
            }
        }
    }
    println!("{recebidos} relatório(s) em 2 s");
}

/// Feature 003: lê o volume e o estado de mudo do HyperX Cloud Flight no SO (somente leitura;
/// não altera o volume do usuário).
#[test]
#[ignore = "exige o receptor, o headset ligado e a saída de áudio ativa no SO"]
fn leitura_de_volume_do_sistema_operacional() {
    let mut audio = ControleAudioSistema::novo().expect("falha ao iniciar subsistema de áudio");
    let estado = audio
        .ler()
        .expect("saída de áudio do HyperX Cloud Flight não encontrada ou indisponível");
    println!(
        "volume atual: {}%, silenciado: {}",
        estado.nivel.valor(),
        estado.silenciado
    );
    assert!(estado.nivel.valor() <= 100);
}

/// Feature 005: verifica a disponibilidade do bloqueio de scroll no sistema operacional
/// (somente leitura; não aplica grab nem altera o estado do sistema).
#[test]
#[ignore = "exige hardware/ambiente real para inspecionar disponibilidade do scroll"]
fn disponibilidade_do_scroll_no_sistema_operacional() {
    let disponibilidade = BloqueadorScrollSistema::novo().disponibilidade();
    println!("disponibilidade do scroll: {disponibilidade:?}");
}
