//! Conferência da aprovação antes de qualquer geração (spec AC, regras 15 e 16).

use std::path::Path;

use lamina_core::Project;
use lamina_editor::EditorError;
use lamina_export::{
    ApprovalOptions, Warning, approval_existing, approval_photos_found, approval_warnings,
    html_cover_notice,
};

/// O que a caixa mostra antes de gerar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApprovalCheck {
    /// O que muda o que o cliente vê.
    pub warnings: Vec<Warning>,
    /// O que seria substituído, para perguntar.
    pub existing: Vec<String>,
    /// O HTML vai sair com a capa lisa.
    pub cover: Option<String>,
}

/// Confere as fotos, os avisos e os arquivos existentes sem alterar a pasta.
pub fn check_approval(
    project: &Project,
    folder: &Path,
    options: &ApprovalOptions,
) -> Result<ApprovalCheck, EditorError> {
    approval_photos_found(project, options)?;
    Ok(ApprovalCheck {
        warnings: approval_warnings(project, options)?,
        existing: approval_existing(project, folder, options)?,
        cover: html_cover_notice(project, options).map(str::to_owned),
    })
}
