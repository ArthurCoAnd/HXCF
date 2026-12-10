//! Conversão entre bytes HID e tipos de domínio. Bytes brutos não saem deste módulo.

use crate::bateria::porcentagem_de_mv;
use crate::constantes::{
    BYTE_ALTO_CARGA, BYTE_ALTO_VALIDOS, EVENTO_DESLIGADO, EVENTO_LIGADO, LIMITE_CARREGANDO_MV,
    TAMANHOS_RESPOSTA_STATUS,
};

pub(crate) use crate::constantes::CONSULTA_STATUS;

/// Bateria informada por uma resposta de status (research R3, R4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LeituraStatus {
    Nivel(u8),
    Carregando,
    /// "100%, sem carregar" (S1, S3); candidato a "Carga completa".
    CheioSemCarregar,
    ForaDaFaixa,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Relatorio {
    Ligado,
    Desligado,
    RespostaStatus(LeituraStatus),
}

pub(crate) fn interpretar(bytes: &[u8]) -> Option<Relatorio> {
    if bytes == EVENTO_LIGADO {
        Some(Relatorio::Ligado)
    } else if bytes == EVENTO_DESLIGADO {
        Some(Relatorio::Desligado)
    } else if TAMANHOS_RESPOSTA_STATUS.contains(&bytes.len()) {
        Some(Relatorio::RespostaStatus(ler_bateria(bytes[3], bytes[4])))
    } else {
        None
    }
}

/// Bytes 3–4 = tensão em mV, big-endian (S3).
fn ler_bateria(alto: u8, baixo: u8) -> LeituraStatus {
    let mv = u16::from_be_bytes([alto, baixo]);
    if !BYTE_ALTO_VALIDOS.contains(&alto) {
        LeituraStatus::ForaDaFaixa
    } else if mv > LIMITE_CARREGANDO_MV {
        LeituraStatus::Carregando
    } else if alto == BYTE_ALTO_CARGA {
        LeituraStatus::CheioSemCarregar
    } else {
        LeituraStatus::Nivel(porcentagem_de_mv(mv))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn resposta(alto: u8, baixo: u8) -> [u8; 20] {
        let mut r = [0u8; 20];
        r[3] = alto;
        r[4] = baixo;
        r
    }

    fn leitura(alto: u8, baixo: u8) -> Option<LeituraStatus> {
        match interpretar(&resposta(alto, baixo)) {
            Some(Relatorio::RespostaStatus(l)) => Some(l),
            _ => None,
        }
    }

    #[test]
    fn consulta_de_status_tem_o_formato_documentado() {
        let mut esperado = [0u8; 20];
        esperado[..3].copy_from_slice(&[0x21, 0xFF, 0x05]);
        assert_eq!(CONSULTA_STATUS, esperado);
    }

    #[test]
    fn interpreta_eventos_e_respostas() {
        assert_eq!(interpretar(&[0x64, 0x01]), Some(Relatorio::Ligado));
        assert_eq!(interpretar(&[0x64, 0x03]), Some(Relatorio::Desligado));
        assert!(matches!(
            interpretar(&[0x0F; 15]),
            Some(Relatorio::RespostaStatus(LeituraStatus::Nivel(_)))
        ));
        assert!(matches!(
            interpretar(&[0x0F; 20]),
            Some(Relatorio::RespostaStatus(LeituraStatus::Nivel(_)))
        ));
    }

    #[test]
    fn rejeita_bytes_invalidos() {
        assert_eq!(interpretar(&[]), None);
        assert_eq!(interpretar(&[0x64]), None);
        assert_eq!(interpretar(&[0x0F; 14]), None);
        assert_eq!(interpretar(&[0x0F; 21]), None);
        // Mudo do microfone (fora desta feature): `65 04` mutado, `65 00` desmutado. O `65 00`
        // chega logo depois de `64 01` no hardware (research R5, T030).
        assert_eq!(interpretar(&[0x65, 0x04]), None, "microfone mutado");
        assert_eq!(interpretar(&[0x65, 0x00]), None, "microfone desmutado");
        assert_eq!(interpretar(&[0x64, 0x02]), None);
        assert_eq!(interpretar(&[0x00, 0x01, 0x00, 0x00, 0x00]), None, "volume");
    }

    #[test]
    fn classifica_a_bateria_pelos_bytes_3_e_4() {
        assert_eq!(leitura(0x0E, 0x00), Some(LeituraStatus::Nivel(4))); // 3584 mV
        assert_eq!(leitura(0x0F, 0x0F), Some(LeituraStatus::Nivel(72))); // 3855 mV
        assert_eq!(leitura(0x10, 0x00), Some(LeituraStatus::CheioSemCarregar));
        assert_eq!(leitura(0x10, 0x0B), Some(LeituraStatus::CheioSemCarregar)); // 4107 mV
        assert_eq!(leitura(0x10, 0x0C), Some(LeituraStatus::Carregando)); // 4108 mV
        assert_eq!(leitura(0x10, 0x13), Some(LeituraStatus::Carregando)); // S1 diverge aqui
        for alto in [0x00, 0x0D, 0x11, 0xFF] {
            assert_eq!(
                leitura(alto, 0x50),
                Some(LeituraStatus::ForaDaFaixa),
                "{alto:#04X}"
            );
        }
        let mut curta = [0u8; 15];
        curta[3] = 0x0F;
        curta[4] = 0x0F;
        assert_eq!(
            interpretar(&curta),
            Some(Relatorio::RespostaStatus(LeituraStatus::Nivel(72)))
        );
    }
}
