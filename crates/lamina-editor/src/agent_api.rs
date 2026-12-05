//! Pequena fachada de operações internas usadas por `lamina-agent`.
//! O restante do agente chama APIs públicas do editor diretamente.

use lamina_core::{PhotoId, Project, TextBox};

use crate::{Editor, EditorError, TextChange};

pub use crate::editor::cover::CoverZone;

/// Preenche uma das áreas da capa com uma foto, preservando as demais áreas.
pub fn fill_cover_zone(
    project: &mut Project,
    zone: CoverZone,
    photo: PhotoId,
) -> Result<(), EditorError> {
    crate::editor::cover::fill_zone(project, zone, photo)
}

/// Organiza fotos nas faces da capa sem atravessar a lombada.
pub fn arrange_cover(project: &mut Project, photos: &[PhotoId]) -> Result<(), EditorError> {
    crate::editor::cover::arrange(project, photos)
}

/// Fecha a projeção da capa e retorna à sessão do álbum.
pub fn leave_cover(editor: &mut Editor) {
    editor.leave_cover();
}

/// Aplica uma alteração tipográfica ao texto do quadro.
pub fn apply_text_change(text: &mut TextBox, change: TextChange) {
    change.apply(text);
}
