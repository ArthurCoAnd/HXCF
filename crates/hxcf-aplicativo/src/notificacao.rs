//! Notificação nativa do SO (research R7 da 002). Uma tentativa por aviso; sem repetir em falha.

#[derive(Debug, thiserror::Error)]
#[error("falha ao mostrar a notificação: {0}")]
pub struct ErroNotificacao(#[from] notify_rust::error::Error);

pub fn mostrar(titulo: &str, corpo: &str) -> Result<(), ErroNotificacao> {
    // Sem `app_id`, no Windows ela aparece atribuída ao PowerShell (spike T002).
    notify_rust::Notification::new()
        .summary(titulo)
        .body(corpo)
        .show()?;
    Ok(())
}
