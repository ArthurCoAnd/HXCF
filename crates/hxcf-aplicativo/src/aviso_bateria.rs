//! Aviso de bateria baixa (FR-004, research R9): uma vez por descarga, com o valor já filtrado.

use hxcf_nucleo::{Bateria, EstadoCarga};

pub const LIMITE_AVISO: u8 = 15;
/// 5 pontos acima do limite: cobre a carga feita com o headset desligado sem rearmar por causa
/// da recuperação de tensão em repouso.
pub const LIMITE_REARME: u8 = 20;

pub struct AvisoBateria {
    armado: bool,
}

impl AvisoBateria {
    pub fn novo() -> Self {
        Self { armado: true }
    }

    /// Recebe a bateria de cada `Retrato`; `true` = mostrar a notificação agora. Com o aviso
    /// desligado, o estado anda igual, mas nada é mostrado (nem depois, ao religar).
    pub fn observar(&mut self, bateria: Option<&Bateria>, aviso_ligado: bool) -> bool {
        let Some(b) = bateria else {
            return false;
        };
        let nivel = b.nivel.map(|n| n.valor());
        match (b.carga, nivel) {
            (EstadoCarga::Carregando | EstadoCarga::Completo, _) => self.armado = true,
            (EstadoCarga::Descarregando, Some(n)) if n >= LIMITE_REARME => self.armado = true,
            (EstadoCarga::Descarregando, Some(n)) if n <= LIMITE_AVISO && self.armado => {
                self.armado = false;
                return aviso_ligado;
            }
            _ => {}
        }
        false
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use hxcf_nucleo::NivelBateria;

    enum L {
        N(u8),
        Carregando,
        Nada,
    }

    fn avisos(sequencia: &[L], aviso_ligado: bool) -> usize {
        let mut a = AvisoBateria::novo();
        sequencia
            .iter()
            .filter(|l| {
                let b = match l {
                    L::N(n) => Some(Bateria {
                        nivel: NivelBateria::novo(*n),
                        carga: EstadoCarga::Descarregando,
                    }),
                    L::Carregando => Some(Bateria {
                        nivel: None,
                        carga: EstadoCarga::Carregando,
                    }),
                    L::Nada => None,
                };
                a.observar(b.as_ref(), aviso_ligado)
            })
            .count()
    }

    #[test]
    fn segue_os_vetores_do_data_model() {
        use L::*;
        assert_eq!(avisos(&[N(16), N(15), N(14)], true), 1);
        assert_eq!(avisos(&[N(16), N(15), N(16), N(15)], true), 1);
        assert_eq!(avisos(&[N(12)], true), 1, "abrir com 12%");
        assert_eq!(avisos(&[N(15), Nada, N(15)], true), 1);
        assert_eq!(avisos(&[N(15), Carregando, N(15)], true), 2);
        assert_eq!(
            avisos(&[N(15), Nada, N(90), N(15)], true),
            2,
            "carregado desligado"
        );
        assert_eq!(
            avisos(&[N(15), Nada, N(17), N(15)], true),
            1,
            "recuperação em repouso"
        );
        assert_eq!(avisos(&[N(15)], false), 0);
    }

    #[test]
    fn religar_a_preferencia_nao_avisa_retroativamente() {
        let mut a = AvisoBateria::novo();
        let baixa = Bateria {
            nivel: NivelBateria::novo(12),
            carga: EstadoCarga::Descarregando,
        };
        assert!(!a.observar(Some(&baixa), false));
        assert!(!a.observar(Some(&baixa), true));
    }
}
