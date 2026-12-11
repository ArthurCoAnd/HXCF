//! Textos da interface (contracts/ui-mensagens.md). Toda mensagem de erro diz o que fazer (FR-007).

use hxcf_nucleo::{
    Bateria, ErroAudio, ErroDispositivo, ErroScroll, EstadoCarga, EstadoConexao,
    MotivoIndisponibilidadeScroll, NivelVolume,
};

/// Cor semântica do ponto do chip e do ícone da bandeja (DESIGN.md §6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tom {
    Sucesso,
    Aviso,
    Erro,
    Desabilitado,
}

pub struct Apresentacao {
    pub chip: &'static str,
    /// Título da janela e dica (tooltip) da bandeja.
    pub titulo: String,
    pub acao: Option<&'static str>,
    pub tom: Tom,
}

pub const FALHA_INICIAR_HID: &str = "Não foi possível acessar os dispositivos USB. Reinicie o aplicativo; se persistir, reinicie o computador.";
pub const FALHA_ATIVAR_INICIO: &str = "Não foi possível ativar o início automático. Verifique se a pasta ~/.config/autostart pode ser gravada (Linux) ou tente novamente (Windows).";
pub const FALHA_DESATIVAR_INICIO: &str = "Não foi possível desativar o início automático. Remova a entrada HXCF dos aplicativos de inicialização do sistema.";

/// `None` = o monitor ainda não mandou o primeiro estado.
pub fn apresentar(estado: Option<&EstadoConexao>) -> Apresentacao {
    let (chip, titulo, acao, tom) = match estado {
        None => (
            "Procurando…",
            "Procurando o headset…".to_string(),
            None,
            Tom::Desabilitado,
        ),
        Some(EstadoConexao::Conectado(d)) => (
            "Conectado",
            format!("Conectado — {}", d.modelo.nome()),
            None,
            Tom::Sucesso,
        ),
        Some(EstadoConexao::HeadsetDesligado(_)) => (
            "Headset desligado",
            "Headset desligado ou fora de alcance".into(),
            Some("Ligue o headset e aproxime-o do receptor USB."),
            Tom::Aviso,
        ),
        Some(EstadoConexao::NaoEncontrado) => (
            "Headset não encontrado",
            "Headset não encontrado".into(),
            Some("Conecte o receptor USB do HyperX Cloud Flight."),
            Tom::Desabilitado,
        ),
        Some(EstadoConexao::SemPermissao(_)) => (
            "Sem permissão",
            "Sem permissão para acessar o headset".into(),
            Some(
                "Instale a regra udev do HXCF (veja o README, seção Linux) e reconecte o receptor. Não execute o aplicativo como administrador.",
            ),
            Tom::Erro,
        ),
        Some(EstadoConexao::Ocupado(_)) => (
            "Em uso por outro programa",
            "Headset em uso por outro programa".into(),
            Some(
                "Feche o software oficial da HyperX ou outro programa que esteja usando o headset.",
            ),
            Tom::Aviso,
        ),
    };
    Apresentacao {
        chip,
        titulo,
        acao,
        tom,
    }
}

pub fn texto_aviso(erro: &ErroDispositivo) -> &'static str {
    match erro {
        ErroDispositivo::Desconectado => {
            "O receptor USB foi removido. A operação foi cancelada; conecte-o novamente."
        }
        _ => {
            "Falha ao se comunicar com o headset. Feche outros programas que usem o headset, reconecte o receptor USB e, se persistir, reinicie o aplicativo."
        }
    }
}

/// Cor do anel e do número do cartão de bateria (DESIGN.md §6.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TomBateria {
    Normal,
    /// ≤ 15%: `COR_AVISO`.
    Baixa,
    /// ≤ 5%: `VERMELHO_A400`.
    Critica,
}

/// Cartão "Bateria" (contracts/ui-bateria.md da 002).
#[derive(Debug, Clone, PartialEq)]
pub struct ApresentacaoBateria {
    /// "`n`%" ou "—" (sem leitura ou carregando).
    pub centro: String,
    /// Parte preenchida do anel, de 0 a 1.
    pub fracao: f32,
    pub tom: TomBateria,
    pub linha: Option<&'static str>,
    pub carregando: bool,
}

pub const BATERIA_BAIXA: &str = "Bateria baixa";
pub const CARREGANDO: &str = "Carregando";
pub const CARGA_COMPLETA: &str = "Carga completa";
pub const OPCAO_AVISO_BATERIA: &str = "Avisar quando a bateria estiver baixa";
pub const TITULO_NOTIFICACAO_BATERIA: &str = "Bateria do headset baixa";
pub const FALHA_SALVAR_PREFERENCIA: &str = "Não foi possível salvar a preferência. Verifique se a pasta de configuração do usuário (%APPDATA%\\HXCF ou ~/.config/hxcf) pode ser gravada.";
#[cfg(windows)]
pub const FALHA_NOTIFICACAO: &str = "Não foi possível mostrar a notificação de bateria baixa. Verifique se as notificações estão ativadas nas Configurações do Windows.";
#[cfg(not(windows))]
pub const FALHA_NOTIFICACAO: &str = "Não foi possível mostrar a notificação de bateria baixa. Verifique se o ambiente gráfico tem um serviço de notificações ativo.";

pub fn corpo_notificacao_bateria(nivel: u8) -> String {
    format!("O HyperX Cloud Flight está com {nivel}% de bateria. Conecte o cabo de carga.")
}

pub fn apresentar_bateria(bateria: Option<&Bateria>) -> ApresentacaoBateria {
    let sem_numero = |linha, carregando| ApresentacaoBateria {
        centro: "—".into(),
        fracao: 0.0,
        tom: TomBateria::Normal,
        linha,
        carregando,
    };
    let Some(b) = bateria else {
        return sem_numero(None, false);
    };
    let Some(n) = b.nivel.map(|n| n.valor()) else {
        return sem_numero(
            (b.carga == EstadoCarga::Carregando).then_some(CARREGANDO),
            b.carga == EstadoCarga::Carregando,
        );
    };
    let (tom, linha) = match (b.carga, n) {
        (EstadoCarga::Completo, _) => (TomBateria::Normal, Some(CARGA_COMPLETA)),
        (EstadoCarga::Carregando, _) => (TomBateria::Normal, Some(CARREGANDO)),
        (EstadoCarga::Descarregando, 0..=5) => (TomBateria::Critica, Some(BATERIA_BAIXA)),
        (EstadoCarga::Descarregando, 6..=15) => (TomBateria::Baixa, Some(BATERIA_BAIXA)),
        (EstadoCarga::Descarregando, _) => (TomBateria::Normal, None),
    };
    ApresentacaoBateria {
        centro: format!("{n}%"),
        fracao: f32::from(n) / 100.0,
        tom,
        linha,
        carregando: b.carga == EstadoCarga::Carregando,
    }
}

pub fn texto_extras(receptores_extras: usize) -> Option<&'static str> {
    (receptores_extras > 0).then_some(
        "Mais de um receptor encontrado; o HXCF continua usando o atual. Remova os outros para usar outro.",
    )
}

pub const TITULO_VOLUME: &str = "Volume";
pub const TEXTO_SILENCIADO: &str = "Silenciado";
pub const ACAO_SILENCIAR: &str = "Silenciar áudio";
pub const ACAO_REATIVAR: &str = "Reativar áudio";
pub const NOME_ACESSIVEL_SLIDER: &str = "Volume do headset";
pub const AUDIO_INDISPONIVEL: &str = "Saída de áudio do headset indisponível — verifique se o HyperX Cloud Flight está habilitado nas configurações de som do sistema.";
pub const FALHA_LER_VOLUME: &str =
    "Não foi possível ler o volume do headset — verifique o serviço de áudio do sistema.";
pub const FALHA_APLICAR_VOLUME: &str = "Não foi possível alterar o volume — verifique se o dispositivo de áudio está ativo nas configurações do sistema.";

pub fn formatar_volume(nivel: Option<NivelVolume>) -> String {
    match nivel {
        Some(n) => format!("{}%", n.valor()),
        None => "—".into(),
    }
}

pub fn texto_erro_audio(erro: &ErroAudio) -> &'static str {
    match erro {
        ErroAudio::Indisponivel => AUDIO_INDISPONIVEL,
        ErroAudio::FalhaLeitura(_) => FALHA_LER_VOLUME,
        ErroAudio::FalhaEscrita(_) => FALHA_APLICAR_VOLUME,
    }
}

pub const TITULO_CONFIGURACOES: &str = "Configurações";
pub const ROTULO_DESABILITAR_SCROLL: &str = "Desabilitar roda de volume";

pub fn texto_indisponibilidade_scroll(motivo: MotivoIndisponibilidadeScroll) -> &'static str {
    match motivo {
        MotivoIndisponibilidadeScroll::PlataformaSemSuporte => {
            "Indisponível no Windows sem privilégios de administrador — use o controle de volume do aplicativo."
        }
        MotivoIndisponibilidadeScroll::SemPermissao => {
            "Sem permissão para bloquear a roda — atualize e recarregue a regra udev 70-hxcf.rules."
        }
        MotivoIndisponibilidadeScroll::DispositivoNaoEncontrado => {
            "Controle de roda do headset não encontrado — reconecte o receptor USB."
        }
    }
}

pub fn texto_erro_scroll(erro: &ErroScroll) -> &'static str {
    match erro {
        ErroScroll::PlataformaSemSuporte => {
            texto_indisponibilidade_scroll(MotivoIndisponibilidadeScroll::PlataformaSemSuporte)
        }
        ErroScroll::SemPermissao => {
            texto_indisponibilidade_scroll(MotivoIndisponibilidadeScroll::SemPermissao)
        }
        ErroScroll::DispositivoNaoEncontrado => {
            texto_indisponibilidade_scroll(MotivoIndisponibilidadeScroll::DispositivoNaoEncontrado)
        }
        ErroScroll::FalhaIo(_) => {
            "Não foi possível alterar o bloqueio da roda — reconecte o receptor USB e tente novamente."
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use hxcf_nucleo::{
        ConfigMonitor, Dispositivo, EntradaHid, EventoConexao, Monitor, transporte_simulado,
    };
    use std::time::Duration;

    #[test]
    fn todo_estado_tem_titulo_e_todo_problema_tem_acao() {
        let d = exemplo();
        let estados = [
            EstadoConexao::NaoEncontrado,
            EstadoConexao::SemPermissao(d.clone()),
            EstadoConexao::Ocupado(d.clone()),
            EstadoConexao::HeadsetDesligado(d.clone()),
            EstadoConexao::Conectado(d),
        ];
        for e in &estados {
            let a = apresentar(Some(e));
            assert!(!a.titulo.is_empty() && !a.chip.is_empty(), "{e:?}");
            let conectado = matches!(e, EstadoConexao::Conectado(_));
            assert_eq!(a.acao.is_some(), !conectado, "{e:?}");
        }
        for erro in [
            ErroDispositivo::Desconectado,
            ErroDispositivo::Hid("x".into()),
        ] {
            assert!(!texto_aviso(&erro).is_empty());
        }
        assert!(texto_extras(0).is_none());
        assert!(texto_extras(1).is_some());
    }

    fn bateria(carga: EstadoCarga, nivel: Option<u8>) -> Bateria {
        Bateria {
            nivel: nivel.and_then(hxcf_nucleo::NivelBateria::novo),
            carga,
        }
    }

    #[test]
    fn cartao_de_bateria_segue_o_contrato() {
        use EstadoCarga::*;
        let a = apresentar_bateria(None);
        assert_eq!((a.centro.as_str(), a.linha, a.fracao), ("—", None, 0.0));

        let casos = [
            (Descarregando, 100, TomBateria::Normal, None),
            (Descarregando, 16, TomBateria::Normal, None),
            (Descarregando, 15, TomBateria::Baixa, Some(BATERIA_BAIXA)),
            (Descarregando, 6, TomBateria::Baixa, Some(BATERIA_BAIXA)),
            (Descarregando, 5, TomBateria::Critica, Some(BATERIA_BAIXA)),
            (Completo, 100, TomBateria::Normal, Some(CARGA_COMPLETA)),
        ];
        for (carga, n, tom, linha) in casos {
            let a = apresentar_bateria(Some(&bateria(carga, Some(n))));
            assert_eq!(a.centro, format!("{n}%"));
            assert_eq!((a.tom, a.linha), (tom, linha), "{carga:?} {n}");
        }

        let a = apresentar_bateria(Some(&bateria(Carregando, None)));
        assert_eq!(
            (a.centro.as_str(), a.linha, a.carregando),
            ("—", Some(CARREGANDO), true)
        );
    }

    #[test]
    fn textos_de_bateria_tem_acao() {
        assert!(corpo_notificacao_bateria(15).contains("15%"));
        assert!(corpo_notificacao_bateria(15).contains("Conecte o cabo"));
        assert!(FALHA_NOTIFICACAO.contains("Verifique"));
        assert!(FALHA_SALVAR_PREFERENCIA.contains("Verifique"));
    }

    #[test]
    fn textos_e_formatacao_de_volume_seguem_o_contrato() {
        assert_eq!(formatar_volume(None), "—");
        assert_eq!(formatar_volume(NivelVolume::novo(0)), "0%");
        assert_eq!(formatar_volume(NivelVolume::novo(60)), "60%");
        assert_eq!(formatar_volume(NivelVolume::novo(100)), "100%");

        assert!(AUDIO_INDISPONIVEL.contains("verifique"));
        assert!(texto_erro_audio(&ErroAudio::Indisponivel).contains("verifique"));
        assert!(texto_erro_audio(&ErroAudio::FalhaLeitura("x".into())).contains("verifique"));
        assert!(texto_erro_audio(&ErroAudio::FalhaEscrita("x".into())).contains("verifique"));
    }

    #[test]
    fn textos_de_scroll_tem_acao_e_modo() {
        assert!(
            texto_indisponibilidade_scroll(MotivoIndisponibilidadeScroll::SemPermissao)
                .contains("70-hxcf.rules")
        );
        assert!(
            texto_indisponibilidade_scroll(MotivoIndisponibilidadeScroll::PlataformaSemSuporte)
                .contains("Windows")
        );
        assert!(texto_erro_scroll(&ErroScroll::FalhaIo("x".into())).contains("reconecte"));
    }

    /// `Dispositivo` só é criado pelo núcleo; pega um do monitor simulado.
    fn exemplo() -> Dispositivo {
        let (t, c) = transporte_simulado();
        c.definir_entradas(vec![EntradaHid {
            vid: 0x0951,
            pid: 0x16C4,
            pagina_uso: 0xFF53,
            uso: 0x0303,
            numero_serie: None,
            caminho: "A".into(),
        }]);
        let m = Monitor::iniciar(t, ConfigMonitor::default());
        let evento = m.eventos().recv_timeout(Duration::from_secs(3));
        m.parar();
        match evento {
            Ok(EventoConexao::Estado(r)) => match r.estado {
                EstadoConexao::HeadsetDesligado(d) => d,
                outro => panic!("estado inesperado: {outro:?}"),
            },
            outro => panic!("evento inesperado: {outro:?}"),
        }
    }
}
