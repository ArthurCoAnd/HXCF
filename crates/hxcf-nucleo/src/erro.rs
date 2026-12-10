/// Erros de comunicação com o dispositivo.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroDispositivo {
    #[error("sem permissão para acessar o dispositivo {caminho}")]
    PermissaoNegada { caminho: String },
    #[error("o dispositivo {caminho} está em uso por outro programa")]
    Ocupado { caminho: String },
    #[error("o receptor USB foi desconectado")]
    Desconectado,
    #[error("falha de comunicação HID: {0}")]
    Hid(String),
}
