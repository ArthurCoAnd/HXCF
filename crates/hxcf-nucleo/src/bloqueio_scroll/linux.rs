//! Bloqueio exclusivo da roda de volume no Linux via `evdev` (`EVIOCGRAB`), sem root.

use std::ffi::CString;
use std::fs;
use std::io;
use std::os::fd::RawFd;
use std::path::PathBuf;

use crate::bloqueio_scroll::{
    BloqueadorScroll, eh_dispositivo_cloud_flight, suporta_teclas_volume,
};
use crate::scroll::{
    DisponibilidadeScroll, ErroScroll, EstadoScroll, ModoScroll, MotivoIndisponibilidadeScroll,
};

const EV_KEY: u8 = 0x01;
const TAMANHO_BITMASK_EV_KEY: usize = 32;
// Valores padrão da ABI Linux `<linux/input.h>` em arquiteturas suportadas (x86_64/aarch64).
const EVIOCGRAB: libc::c_ulong = 0x4004_4590;

const fn eviocgbit_ev_key() -> libc::c_ulong {
    // _IOC(_IOC_READ=2, 'E'=0x45, 0x20 + EV_KEY, len)
    (2u64 << 30 | (TAMANHO_BITMASK_EV_KEY as u64) << 16 | 0x45u64 << 8 | (0x20 + EV_KEY as u64))
        as libc::c_ulong
}

/// Bloqueador via `evdev` exclusivo para o nó de entrada do HyperX Cloud Flight.
pub struct BloqueadorScrollSistema {
    fd_ativo: Option<RawFd>,
}

impl Default for BloqueadorScrollSistema {
    fn default() -> Self {
        Self::novo()
    }
}

impl BloqueadorScrollSistema {
    pub fn novo() -> Self {
        Self { fd_ativo: None }
    }

    fn liberar_fd(&mut self) {
        if let Some(fd) = self.fd_ativo.take() {
            // SAFETY: `fd` foi aberto por `open` nesta estrutura e nunca foi fechado antes.
            unsafe {
                let _ = libc::ioctl(fd, EVIOCGRAB, 0 as libc::c_int);
                let _ = libc::close(fd);
            }
        }
    }
}

impl Drop for BloqueadorScrollSistema {
    fn drop(&mut self) {
        self.liberar_fd();
    }
}

enum Descoberta {
    Encontrado(PathBuf),
    SemPermissao,
    NaoEncontrado,
}

fn localizar_no_evdev() -> Descoberta {
    let Ok(entradas) = fs::read_dir("/sys/class/input") else {
        return Descoberta::NaoEncontrado;
    };
    let mut viu_sem_permissao = false;

    for entrada in entradas.flatten() {
        let nome = entrada.file_name();
        let Some(nome_str) = nome.to_str() else {
            continue;
        };
        if !nome_str.starts_with("event") {
            continue;
        }
        let dir_id = entrada.path().join("device/id");
        let Ok(vendor) = fs::read_to_string(dir_id.join("vendor")) else {
            continue;
        };
        let Ok(product) = fs::read_to_string(dir_id.join("product")) else {
            continue;
        };
        if !eh_dispositivo_cloud_flight(&vendor, &product) {
            continue;
        }

        let caminho = PathBuf::from("/dev/input").join(nome_str);
        match abrir_e_verificar_volume(&caminho) {
            Ok(Some(fd)) => {
                // SAFETY: `fd` válido aberto apenas para sondagem nesta busca.
                unsafe {
                    let _ = libc::close(fd);
                }
                return Descoberta::Encontrado(caminho);
            }
            Ok(None) => {}
            Err(ErroScroll::SemPermissao) => viu_sem_permissao = true,
            Err(_) => {}
        }
    }

    if viu_sem_permissao {
        Descoberta::SemPermissao
    } else {
        Descoberta::NaoEncontrado
    }
}

fn abrir_e_verificar_volume(caminho: &PathBuf) -> Result<Option<RawFd>, ErroScroll> {
    let Ok(c_path) = CString::new(caminho.to_string_lossy().as_bytes()) else {
        return Err(ErroScroll::DispositivoNaoEncontrado);
    };
    // SAFETY: `c_path` é uma string C terminada em nulo.
    let fd = unsafe {
        libc::open(
            c_path.as_ptr(),
            libc::O_RDONLY | libc::O_NONBLOCK | libc::O_CLOEXEC,
        )
    };
    if fd < 0 {
        let err = io::Error::last_os_error();
        return match err.raw_os_error() {
            Some(libc::EACCES | libc::EPERM) => Err(ErroScroll::SemPermissao),
            _ => Err(ErroScroll::FalhaIo(err.to_string())),
        };
    }

    let mut bits = [0u8; TAMANHO_BITMASK_EV_KEY];
    // SAFETY: `fd` válido e `bits` tem exatamente `TAMANHO_BITMASK_EV_KEY` bytes.
    let rc = unsafe { libc::ioctl(fd, eviocgbit_ev_key(), bits.as_mut_ptr()) };
    if rc < 0 || !suporta_teclas_volume(&bits) {
        // SAFETY: `fd` válido aberto acima.
        unsafe {
            let _ = libc::close(fd);
        }
        return Ok(None);
    }

    Ok(Some(fd))
}

impl BloqueadorScroll for BloqueadorScrollSistema {
    fn disponibilidade(&self) -> DisponibilidadeScroll {
        if self.fd_ativo.is_some() {
            return DisponibilidadeScroll::Disponivel(ModoScroll::PeloAplicativo);
        }
        match localizar_no_evdev() {
            Descoberta::Encontrado(_) => {
                DisponibilidadeScroll::Disponivel(ModoScroll::PeloAplicativo)
            }
            Descoberta::SemPermissao => {
                DisponibilidadeScroll::Indisponivel(MotivoIndisponibilidadeScroll::SemPermissao)
            }
            Descoberta::NaoEncontrado => DisponibilidadeScroll::Indisponivel(
                MotivoIndisponibilidadeScroll::DispositivoNaoEncontrado,
            ),
        }
    }

    fn definir_desabilitado(&mut self, desabilitado: bool) -> Result<EstadoScroll, ErroScroll> {
        if !desabilitado {
            self.liberar_fd();
            return Ok(EstadoScroll {
                desabilitado: false,
                modo: ModoScroll::PeloAplicativo,
            });
        }
        if self.fd_ativo.is_some() {
            return Ok(EstadoScroll {
                desabilitado: true,
                modo: ModoScroll::PeloAplicativo,
            });
        }

        let caminho = match localizar_no_evdev() {
            Descoberta::Encontrado(c) => c,
            Descoberta::SemPermissao => return Err(ErroScroll::SemPermissao),
            Descoberta::NaoEncontrado => return Err(ErroScroll::DispositivoNaoEncontrado),
        };
        let fd = abrir_e_verificar_volume(&caminho)?.ok_or(ErroScroll::DispositivoNaoEncontrado)?;
        // SAFETY: `fd` válido aberto acima.
        let rc = unsafe { libc::ioctl(fd, EVIOCGRAB, 1 as libc::c_int) };
        if rc < 0 {
            let err = io::Error::last_os_error();
            // SAFETY: `fd` válido aberto acima.
            unsafe {
                let _ = libc::close(fd);
            }
            return match err.raw_os_error() {
                Some(libc::EACCES | libc::EPERM) => Err(ErroScroll::SemPermissao),
                _ => Err(ErroScroll::FalhaIo(err.to_string())),
            };
        }
        self.fd_ativo = Some(fd);
        Ok(EstadoScroll {
            desabilitado: true,
            modo: ModoScroll::PeloAplicativo,
        })
    }
}
