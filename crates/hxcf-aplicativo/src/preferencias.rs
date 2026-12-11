//! Preferências locais (research R8 da 002): `preferencias.conf`, uma `chave=valor` por linha.
//! Arquivo ausente, linha inválida ou valor desconhecido usam o padrão daquela chave.

use std::io;
use std::path::{Path, PathBuf};

const ARQUIVO: &str = "preferencias.conf";
const AVISO_BATERIA_BAIXA: &str = "aviso_bateria_baixa";
const CARGA_COMPLETA_EXPERIMENTAL: &str = "carga_completa_experimental";
const SCROLL_EXPERIMENTAL: &str = "scroll_experimental";
const SCROLL_DESABILITADO: &str = "scroll_desabilitado";

#[derive(Debug, thiserror::Error)]
#[error("falha ao salvar as preferências: {0}")]
pub struct ErroPreferencias(#[from] io::Error);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preferencias {
    /// Notificação nativa de bateria baixa (FR-005). Padrão: ligada.
    pub aviso_bateria_baixa: bool,
    /// "Carga completa" experimental (FR-003). Padrão: desligada; sem controle na UI.
    pub carga_completa_experimental: bool,
    /// Funcionalidade experimental de desabilitar a roda de volume (FR-004). Padrão: desligada.
    pub scroll_experimental: bool,
    /// Preferência de bloqueio da roda de volume (FR-003, preservada ao desativar experimental).
    pub scroll_desabilitado: bool,
}

impl Default for Preferencias {
    fn default() -> Self {
        Self {
            aviso_bateria_baixa: true,
            carga_completa_experimental: false,
            scroll_experimental: false,
            scroll_desabilitado: false,
        }
    }
}

/// `%APPDATA%\HXCF` no Windows.
#[cfg(windows)]
pub fn diretorio_do_usuario() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("HXCF"))
}

/// `$XDG_CONFIG_HOME/hxcf`, com padrão `~/.config/hxcf`, no Linux.
#[cfg(not(windows))]
pub fn diretorio_do_usuario() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))
        .map(|p| p.join("hxcf"))
}

impl Preferencias {
    pub fn ler(diretorio: &Path) -> Preferencias {
        let mut p = Preferencias::default();
        let Ok(texto) = std::fs::read_to_string(diretorio.join(ARQUIVO)) else {
            return p;
        };
        for linha in texto.lines() {
            let Some((chave, valor)) = linha.split_once('=') else {
                continue;
            };
            let valor = match valor.trim() {
                "sim" => true,
                "nao" => false,
                _ => continue,
            };
            match chave.trim() {
                AVISO_BATERIA_BAIXA => p.aviso_bateria_baixa = valor,
                CARGA_COMPLETA_EXPERIMENTAL => p.carga_completa_experimental = valor,
                SCROLL_EXPERIMENTAL => p.scroll_experimental = valor,
                SCROLL_DESABILITADO => p.scroll_desabilitado = valor,
                _ => {}
            }
        }
        p
    }

    pub fn gravar(&self, diretorio: &Path) -> Result<(), ErroPreferencias> {
        let sim_nao = |b: bool| if b { "sim" } else { "nao" };
        std::fs::create_dir_all(diretorio)?;
        std::fs::write(
            diretorio.join(ARQUIVO),
            format!(
                "{AVISO_BATERIA_BAIXA}={}\n{CARGA_COMPLETA_EXPERIMENTAL}={}\n\
                 {SCROLL_EXPERIMENTAL}={}\n{SCROLL_DESABILITADO}={}\n",
                sim_nao(self.aviso_bateria_baixa),
                sim_nao(self.carga_completa_experimental),
                sim_nao(self.scroll_experimental),
                sim_nao(self.scroll_desabilitado)
            ),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn diretorio_de_teste(nome: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("hxcf-teste-{}-{nome}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn sem_arquivo_usa_os_padroes() {
        let d = diretorio_de_teste("ausente");
        assert_eq!(Preferencias::ler(&d), Preferencias::default());
        assert!(Preferencias::default().aviso_bateria_baixa);
        assert!(!Preferencias::default().carga_completa_experimental);
        assert!(!Preferencias::default().scroll_experimental);
        assert!(!Preferencias::default().scroll_desabilitado);
    }

    #[test]
    fn linhas_invalidas_usam_o_padrao_e_a_ultima_valida_vence() {
        let d = diretorio_de_teste("invalidas");
        std::fs::create_dir_all(&d).unwrap_or_default();
        std::fs::write(
            d.join(ARQUIVO),
            "lixo\naviso_bateria_baixa=talvez\ncarga_completa_experimental=sim\n\
             carga_completa_experimental = nao\ncarga_completa_experimental=sim\noutra=sim\n",
        )
        .unwrap_or_default();
        let p = Preferencias::ler(&d);
        assert!(p.aviso_bateria_baixa, "valor desconhecido → padrão");
        assert!(p.carga_completa_experimental, "última linha válida");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn grava_e_rele_criando_o_diretorio() {
        let d = diretorio_de_teste("gravar").join("sub");
        let p = Preferencias {
            aviso_bateria_baixa: false,
            carga_completa_experimental: true,
            scroll_experimental: true,
            scroll_desabilitado: true,
        };
        assert!(p.gravar(&d).is_ok());
        assert_eq!(Preferencias::ler(&d), p);

        // Desativar a opção experimental preserva `scroll_desabilitado`.
        let p_pausado = Preferencias {
            scroll_experimental: false,
            ..p
        };
        assert!(p_pausado.gravar(&d).is_ok());
        let lido = Preferencias::ler(&d);
        assert!(!lido.scroll_experimental);
        assert!(lido.scroll_desabilitado);
        let _ = std::fs::remove_dir_all(d.parent().unwrap_or(&d));
    }
}
