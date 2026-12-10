//! Utilitários compartilhados pelos testes de integração do monitor.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::time::{Duration, Instant};

use hxcf_nucleo::{ConfigMonitor, EntradaHid, EstadoConexao, EventoConexao, Monitor, Retrato};

pub const PID_ANTIGO: u16 = 0x16C4;
pub const PID_NOVO: u16 = 0x1723;

pub fn entrada(
    caminho: &str,
    pid: u16,
    pagina_uso: u16,
    uso: u16,
    serie: Option<&str>,
) -> EntradaHid {
    EntradaHid {
        vid: 0x0951,
        pid,
        pagina_uso,
        uso,
        numero_serie: serie.map(str::to_owned),
        caminho: caminho.into(),
    }
}

/// Receptor com status e eventos no mesmo caminho (como um nó hidraw único).
pub fn receptor(caminho: &str) -> Vec<EntradaHid> {
    vec![
        entrada(caminho, PID_ANTIGO, 0xFF53, 0x0303, None),
        entrada(caminho, PID_ANTIGO, 0xFFC0, 0x0001, None),
    ]
}

/// Receptor com série própria, para cenários com mais de um receptor.
pub fn receptor_com_serie(caminho: &str, serie: &str) -> Vec<EntradaHid> {
    vec![
        entrada(caminho, PID_ANTIGO, 0xFF53, 0x0303, Some(serie)),
        entrada(caminho, PID_ANTIGO, 0xFFC0, 0x0001, Some(serie)),
    ]
}

pub fn config_rapida() -> ConfigMonitor {
    ConfigMonitor {
        intervalo_varredura: Duration::from_millis(20),
        tempo_limite_consulta: Duration::from_millis(100),
        intervalo_consulta_periodica: None,
        carga_completa_experimental: false,
    }
}

/// Espera o próximo `Estado`, ignorando avisos.
pub fn proximo_estado(m: &Monitor, limite: Duration) -> Option<Retrato> {
    let fim = Instant::now() + limite;
    while let Some(resta) = fim.checked_duration_since(Instant::now()) {
        match m.eventos().recv_timeout(resta) {
            Ok(EventoConexao::Estado(r)) => return Some(r),
            Ok(EventoConexao::Aviso(_)) => {}
            Err(_) => return None,
        }
    }
    None
}

/// Espera até um `Estado` que satisfaça `condicao`; guarda os avisos vistos no caminho.
pub fn esperar(
    m: &Monitor,
    condicao: impl Fn(&Retrato) -> bool,
) -> (Retrato, Vec<hxcf_nucleo::ErroDispositivo>) {
    let fim = Instant::now() + Duration::from_secs(3);
    let mut avisos = Vec::new();
    loop {
        let resta = fim
            .checked_duration_since(Instant::now())
            .expect("tempo esgotado esperando o estado");
        match m.eventos().recv_timeout(resta).expect("monitor parou") {
            EventoConexao::Estado(r) if condicao(&r) => return (r, avisos),
            EventoConexao::Estado(_) => {}
            EventoConexao::Aviso(e) => avisos.push(e),
        }
    }
}

pub fn caminho_do_estado(e: &EstadoConexao) -> Option<&str> {
    match e {
        EstadoConexao::NaoEncontrado => None,
        EstadoConexao::SemPermissao(d)
        | EstadoConexao::Ocupado(d)
        | EstadoConexao::HeadsetDesligado(d)
        | EstadoConexao::Conectado(d) => Some(d.id.como_texto()),
    }
}

pub fn conectado(r: &Retrato) -> bool {
    matches!(r.estado, EstadoConexao::Conectado(_))
}

pub fn desligado(r: &Retrato) -> bool {
    matches!(r.estado, EstadoConexao::HeadsetDesligado(_))
}

pub fn nao_encontrado(r: &Retrato) -> bool {
    r.estado == EstadoConexao::NaoEncontrado
}

pub fn eh_consulta(bytes: &[u8]) -> bool {
    bytes.len() == 20 && bytes[..3] == [0x21, 0xFF, 0x05] && bytes[3..].iter().all(|b| *b == 0)
}

/// Bytes 3–4 de uma resposta de status com a tensão dada (mV, big-endian).
pub fn mv(milivolts: u16) -> [u8; 2] {
    milivolts.to_be_bytes()
}

/// Resposta de status de 20 bytes, como o headset envia, com a tensão dada.
pub fn resposta_status(milivolts: u16) -> Vec<u8> {
    let mut r = vec![0u8; 20];
    r[3..5].copy_from_slice(&mv(milivolts));
    r
}

/// Nível exibido no retrato, se houver.
pub fn nivel(r: &Retrato) -> Option<u8> {
    r.bateria.and_then(|b| b.nivel).map(|n| n.valor())
}
