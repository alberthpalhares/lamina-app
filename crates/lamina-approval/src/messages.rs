//! Textos de andamento e confirmação da aprovação do cliente.

use std::path::Path;

use lamina_export::approval_question;

use crate::ApprovalForm;

/// O título e o texto da pergunta de substituir (AC, regra 14).
pub fn approval_replace(existing: usize, folder: &Path, form: &ApprovalForm) -> (String, String) {
    let name = folder.file_name().map_or_else(
        || folder.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    approval_question(existing, &name, form.jpg && !form.all_spreads)
}

/// "Gerando 3 de 41…".
pub fn approval_progress(done: usize, total: usize) -> String {
    format!("Gerando {done} de {total}…")
}
