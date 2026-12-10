//! Tipos de domínio da bateria e conversão de tensão em porcentagem (feature 002).

use crate::constantes::{COEFICIENTES_CURVA, FATOR_LINEAR, LIMITE_CHEIO_MV, LIMITE_LINEAR_MV};
use crate::protocolo::LeituraStatus;

/// Porcentagem de bateria, sempre entre 0 e 100 (FR-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NivelBateria(u8);

impl NivelBateria {
    pub fn novo(valor: u8) -> Option<NivelBateria> {
        (valor <= 100).then_some(NivelBateria(valor))
    }

    pub fn valor(&self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoCarga {
    Descarregando,
    Carregando,
    /// Só emitido com `ConfigMonitor::carga_completa_experimental` (FR-003).
    Completo,
}

/// O que a UI recebe: nível já filtrado (FR-008) e estado de carga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bateria {
    /// `None` enquanto carrega: o headset não informa a porcentagem.
    pub nivel: Option<NivelBateria>,
    pub carga: EstadoCarga,
}

/// Converte a tensão (mV) em porcentagem pela curva da S3 (research R2). Em `f64`: os termos
/// do polinômio chegam a ~3×10⁷ e se cancelam até ~100.
pub(crate) fn porcentagem_de_mv(mv: u16) -> u8 {
    let v = f64::from(mv);
    let nivel = if mv > LIMITE_CHEIO_MV {
        100.0
    } else if mv > LIMITE_LINEAR_MV {
        COEFICIENTES_CURVA
            .iter()
            .rev()
            .fold(0.0, |acumulado, c| acumulado * v + c)
    } else {
        FATOR_LINEAR * v
    };
    nivel.round().clamp(0.0, 100.0) as u8
}

/// Valor exibido de uma conexão (FR-008): sem carregar, só desce, e só depois de 2 leituras
/// seguidas abaixo dele. É criado ao entrar em `Conectado` e descartado ao sair.
pub(crate) struct FiltroExibicao {
    exibido: Option<Bateria>,
    abaixo_seguidas: u8,
    carga_completa_experimental: bool,
}

impl FiltroExibicao {
    pub(crate) fn novo(carga_completa_experimental: bool) -> Self {
        Self {
            exibido: None,
            abaixo_seguidas: 0,
            carga_completa_experimental,
        }
    }

    /// Nova conexão: a próxima leitura é mostrada direto, mesmo que seja maior.
    pub(crate) fn reiniciar(&mut self) {
        self.exibido = None;
        self.abaixo_seguidas = 0;
    }

    pub(crate) fn exibido(&self) -> Option<Bateria> {
        self.exibido
    }

    pub(crate) fn registrar(&mut self, leitura: LeituraStatus) {
        let n = match leitura {
            LeituraStatus::ForaDaFaixa => return,
            LeituraStatus::Carregando => return self.mostrar(EstadoCarga::Carregando, None),
            LeituraStatus::CheioSemCarregar if self.carga_completa_experimental => {
                return self.mostrar(EstadoCarga::Completo, NivelBateria::novo(100));
            }
            LeituraStatus::CheioSemCarregar => 100,
            LeituraStatus::Nivel(n) => n,
        };
        let atual = match self.exibido {
            Some(Bateria {
                carga: EstadoCarga::Descarregando,
                nivel: Some(atual),
            }) => atual.valor(),
            // Primeira leitura da conexão, ou a carga acabou: mostra direto.
            _ => return self.mostrar(EstadoCarga::Descarregando, NivelBateria::novo(n)),
        };
        if n >= atual {
            self.abaixo_seguidas = 0;
            return;
        }
        self.abaixo_seguidas += 1;
        if self.abaixo_seguidas >= 2 {
            self.mostrar(EstadoCarga::Descarregando, NivelBateria::novo(n));
        }
    }

    fn mostrar(&mut self, carga: EstadoCarga, nivel: Option<NivelBateria>) {
        self.exibido = Some(Bateria { nivel, carga });
        self.abaixo_seguidas = 0;
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use LeituraStatus::{Carregando, CheioSemCarregar, ForaDaFaixa, Nivel};

    fn filtro_em(n: u8, flag: bool) -> FiltroExibicao {
        let mut f = FiltroExibicao::novo(flag);
        f.registrar(Nivel(n));
        f
    }

    fn exibido(f: &FiltroExibicao) -> Option<(EstadoCarga, Option<u8>)> {
        f.exibido().map(|b| (b.carga, b.nivel.map(|n| n.valor())))
    }

    #[test]
    fn filtro_segue_os_vetores_do_data_model() {
        let vetores: [(&[LeituraStatus], u8); 6] = [
            (&[Nivel(41)], 42),
            (&[Nivel(41), Nivel(41)], 41),
            (&[Nivel(41), Nivel(42), Nivel(41)], 42),
            (&[Nivel(41), ForaDaFaixa, Nivel(40)], 40),
            (&[Nivel(43)], 42),
            (&[Carregando, Nivel(60)], 60),
        ];
        for (leituras, esperado) in vetores {
            let mut f = filtro_em(42, false);
            for l in leituras {
                f.registrar(*l);
            }
            assert_eq!(
                exibido(&f),
                Some((EstadoCarga::Descarregando, Some(esperado))),
                "{leituras:?}"
            );
        }
    }

    #[test]
    fn primeira_leitura_e_mostrada_direto_e_fora_da_faixa_e_ignorada() {
        let mut f = FiltroExibicao::novo(false);
        f.registrar(ForaDaFaixa);
        assert_eq!(f.exibido(), None);
        f.registrar(Nivel(87));
        assert_eq!(exibido(&f), Some((EstadoCarga::Descarregando, Some(87))));
    }

    #[test]
    fn carregando_nao_tem_numero() {
        let mut f = filtro_em(42, false);
        f.registrar(Carregando);
        assert_eq!(exibido(&f), Some((EstadoCarga::Carregando, None)));
    }

    #[test]
    fn cheio_sem_carregar_sem_flag_e_100_por_cento_descarregando() {
        let mut f = FiltroExibicao::novo(false);
        f.registrar(Carregando);
        f.registrar(CheioSemCarregar);
        assert_eq!(exibido(&f), Some((EstadoCarga::Descarregando, Some(100))));
        // Como Nivel(100): não sobe um valor já exibido.
        let mut f = filtro_em(60, false);
        f.registrar(CheioSemCarregar);
        assert_eq!(exibido(&f), Some((EstadoCarga::Descarregando, Some(60))));
    }

    #[test]
    fn cheio_sem_carregar_com_flag_e_completo_e_depois_o_nivel_vem_direto() {
        let mut f = FiltroExibicao::novo(true);
        f.registrar(Carregando);
        f.registrar(CheioSemCarregar);
        assert_eq!(exibido(&f), Some((EstadoCarga::Completo, Some(100))));
        f.registrar(Nivel(98));
        assert_eq!(exibido(&f), Some((EstadoCarga::Descarregando, Some(98))));
    }

    #[test]
    fn nivel_aceita_so_0_a_100() {
        assert_eq!(NivelBateria::novo(0).map(|n| n.valor()), Some(0));
        assert_eq!(NivelBateria::novo(100).map(|n| n.valor()), Some(100));
        assert_eq!(NivelBateria::novo(101), None);
        assert_eq!(NivelBateria::novo(255), None);
    }

    #[test]
    fn conversao_segue_os_vetores_da_research_r2() {
        let vetores = [
            (0, 0),
            (3584, 4),
            (3648, 5),
            (3649, 5),
            (3700, 16),
            (3800, 55),
            (3900, 82),
            (3950, 93),
            (3975, 100),
            (3976, 100),
            (4107, 100),
        ];
        for (mv, esperado) in vetores {
            assert_eq!(porcentagem_de_mv(mv), esperado, "{mv} mV");
        }
    }
}
