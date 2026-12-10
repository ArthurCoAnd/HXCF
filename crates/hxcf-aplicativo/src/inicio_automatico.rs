//! Opção "Iniciar com o sistema" (FR-009). A própria entrada do SO é a fonte de verdade
//! (research R15): valor na chave Run do HKCU (Windows) ou arquivo XDG autostart (Linux).

use std::io;
use std::path::Path;

/// Argumento usado pela entrada de início automático: abre só na bandeja.
pub const ARGUMENTO_BANDEJA: &str = "--bandeja";

#[derive(Debug, thiserror::Error)]
#[error("falha ao alterar o início automático: {0}")]
pub struct ErroInicioAutomatico(#[from] io::Error);

pub struct InicioAutomatico {
    #[cfg(windows)]
    nome_valor: String,
    #[cfg(not(windows))]
    arquivo: std::path::PathBuf,
}

#[cfg(windows)]
impl InicioAutomatico {
    const CHAVE_RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

    pub fn do_usuario() -> Option<Self> {
        Some(Self {
            nome_valor: "HXCF".into(),
        })
    }

    fn chave_run() -> io::Result<winreg::RegKey> {
        winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .create_subkey(Self::CHAVE_RUN)
            .map(|(chave, _)| chave)
    }

    pub fn ativado(&self) -> bool {
        Self::chave_run()
            .and_then(|c| c.get_value::<String, _>(&self.nome_valor))
            .is_ok()
    }

    pub fn definir(&self, ativar: bool, executavel: &Path) -> Result<(), ErroInicioAutomatico> {
        let chave = Self::chave_run()?;
        if ativar {
            let comando = format!("\"{}\" {ARGUMENTO_BANDEJA}", executavel.display());
            chave.set_value(&self.nome_valor, &comando)?;
        } else {
            match chave.delete_value(&self.nome_valor) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e.into()),
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
impl InicioAutomatico {
    pub fn do_usuario() -> Option<Self> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))?;
        Some(Self {
            arquivo: base.join("autostart").join("hxcf.desktop"),
        })
    }

    pub fn ativado(&self) -> bool {
        self.arquivo.is_file()
    }

    pub fn definir(&self, ativar: bool, executavel: &Path) -> Result<(), ErroInicioAutomatico> {
        if !ativar {
            return match std::fs::remove_file(&self.arquivo) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e.into()),
                _ => Ok(()),
            };
        }
        if let Some(pasta) = self.arquivo.parent() {
            std::fs::create_dir_all(pasta)?;
        }
        // Escapes exigidos pela especificação Desktop Entry dentro de aspas.
        let mut exe = String::new();
        for c in executavel.display().to_string().chars() {
            if matches!(c, '"' | '`' | '$' | '\\') {
                exe.push('\\');
            }
            exe.push(c);
        }
        let conteudo = format!(
            "[Desktop Entry]\nType=Application\nName=HXCF\nComment=Estado do HyperX Cloud Flight\nExec=\"{exe}\" {ARGUMENTO_BANDEJA}\nX-GNOME-Autostart-enabled=true\n"
        );
        std::fs::write(&self.arquivo, conteudo)?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    #![allow(clippy::unwrap_used)]
    use super::*;

    fn de_teste() -> InicioAutomatico {
        #[cfg(windows)]
        return InicioAutomatico {
            nome_valor: format!("HXCF-teste-{}", std::process::id()),
        };
        #[cfg(not(windows))]
        return InicioAutomatico {
            arquivo: std::env::temp_dir()
                .join(format!("hxcf-teste-{}", std::process::id()))
                .join("autostart/hxcf.desktop"),
        };
    }

    /// Remove a entrada de teste mesmo se uma asserção falhar.
    struct Limpeza(InicioAutomatico);
    impl Drop for Limpeza {
        fn drop(&mut self) {
            let _ = self.0.definir(false, Path::new(""));
        }
    }

    #[test]
    fn ativa_le_e_desativa() {
        let entrada = Limpeza(de_teste());
        let exe = Path::new("/opt/hxcf com espaço/hxcf");
        assert!(!entrada.0.ativado(), "desligado por padrão");
        entrada.0.definir(true, exe).unwrap();
        assert!(entrada.0.ativado());
        #[cfg(not(windows))]
        {
            let texto = std::fs::read_to_string(&entrada.0.arquivo).unwrap();
            assert!(texto.contains("Exec=\"/opt/hxcf com espaço/hxcf\" --bandeja"));
        }
        entrada.0.definir(false, exe).unwrap();
        assert!(!entrada.0.ativado());
        entrada.0.definir(false, exe).unwrap();
    }
}
