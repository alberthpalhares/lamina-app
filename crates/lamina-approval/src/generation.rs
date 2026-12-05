//! Orquestração das imagens de cache e gravação das preferências após sucesso.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use lamina_core::{Photo, PhotoId, Project};
use lamina_editor::{Cache, EditorError};
use lamina_export::{
    ApprovalOptions, ApprovalReport, approval_photos_found, approval_summary, export_approval,
};
use lamina_media::approval_source;

use crate::store::{ApprovalStore, PhotographerData};

/// Gera os arquivos depois de conferir todas as fotos. `progress` recebe feitos e total.
pub fn generate_approval(
    project: &Project,
    folder: &Path,
    options: &ApprovalOptions,
    cache: &Cache,
    progress: &dyn Fn(usize, usize),
) -> Result<ApprovalReport, EditorError> {
    approval_photos_found(project, options)?;
    let copies = |find: &dyn Fn(&Photo) -> Option<PathBuf>| -> HashMap<PhotoId, PathBuf> {
        project
            .photos
            .iter()
            .filter_map(|photo| Some((photo.id, find(photo)?)))
            .collect()
    };
    let source = approval_source(
        copies(&|photo| cache.thumbnail(photo)),
        copies(&|photo| cache.screen(photo)),
    );
    Ok(export_approval(
        project, folder, &source, options, progress,
    )?)
}

/// Gera primeiro; só persiste as preferências quando o exportador devolve relatório de sucesso.
pub fn generate_approval_and_finish(
    project: &Project,
    folder: &Path,
    options: &ApprovalOptions,
    cache: &Cache,
    store: ApprovalStore,
    data: PhotographerData,
    progress: &dyn Fn(usize, usize),
) -> Result<String, EditorError> {
    let report = generate_approval(project, folder, options, cache, progress)?;
    Ok(approval_finished(store, data, &report))
}

/// Guarda os dados do fotógrafo após gerar e devolve o resumo. Falha ao guardar só acrescenta um aviso.
pub fn approval_finished(
    mut store: ApprovalStore,
    data: PhotographerData,
    report: &ApprovalReport,
) -> String {
    store.data = data;
    let mut text = approval_summary(report);
    if let Err(problem) = store.save() {
        text.push('\n');
        text.push_str(&problem);
    }
    text
}
