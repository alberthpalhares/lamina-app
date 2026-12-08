//! A decisão antes de reduzir fotos de uma diagramação manual (spec ML, FQ e EG).

use lamina_core::{FrameContent, FrameId, PhotoId};

use super::{CrossTarget, Editor};
use crate::photos::{Filter, PhotoItem, photo_list};
use crate::removing::{remaining_in_part, remove_empty_frames, remove_photos};
use crate::suggestions::Part;
use crate::{EditorError, edits_cross};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManualChangeKind {
    MovePhoto,
    RemovePhotos,
    RemoveEmptyFrames,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManualChangePrompt {
    pub kind: ManualChangeKind,
    pub title: String,
    pub message: String,
    pub keep_label: String,
    pub replacement_question: String,
    pub choosing_replacement: bool,
    pub replacement_number: usize,
    pub replacement_total: usize,
}

#[derive(Debug, Clone)]
pub(super) enum ManualOperation {
    Move {
        spread: usize,
        frame: FrameId,
        target: CrossTarget,
        photo: PhotoId,
    },
    RemovePhotos {
        spread: usize,
        frames: Vec<FrameId>,
        removed: Vec<PhotoId>,
    },
    RemoveFrames {
        spread: usize,
        frames: Vec<FrameId>,
        empty: Vec<FrameId>,
    },
}

#[derive(Debug, Clone)]
pub(super) struct PendingManualChange {
    operation: ManualOperation,
    part: Part,
    remaining: usize,
    replacements: Vec<PhotoId>,
    choosing: bool,
}

impl ManualOperation {
    fn spread(&self) -> usize {
        match self {
            Self::Move { spread, .. }
            | Self::RemovePhotos { spread, .. }
            | Self::RemoveFrames { spread, .. } => *spread,
        }
    }

    fn replacement_total(&self) -> usize {
        match self {
            Self::Move { .. } => 1,
            Self::RemovePhotos { frames, .. } => frames.len(),
            Self::RemoveFrames { empty, .. } => empty.len(),
        }
    }

    fn blocked(&self) -> Vec<PhotoId> {
        match self {
            Self::Move { photo, .. } => vec![*photo],
            Self::RemovePhotos { removed, .. } => removed.clone(),
            Self::RemoveFrames { .. } => Vec::new(),
        }
    }

    fn label(&self) -> String {
        match self {
            Self::Move { spread, target, .. } => {
                let to = match target {
                    CrossTarget::Frame { spread, .. } | CrossTarget::Spread(spread) => *spread,
                };
                format!("Mover foto · lâmina {} → {}", spread + 1, to + 1)
            }
            Self::RemovePhotos { frames, .. } if frames.len() == 1 => "Tirar foto".to_owned(),
            Self::RemovePhotos { frames, .. } => format!("Tirar {} fotos", frames.len()),
            Self::RemoveFrames { frames, .. } if frames.len() == 1 => "Apagar quadro".to_owned(),
            Self::RemoveFrames { frames, .. } => format!("Apagar {} quadros", frames.len()),
        }
    }
}

impl Editor {
    pub fn manual_change_prompt(&self) -> Option<ManualChangePrompt> {
        let pending = self.manual_change.as_ref()?;
        let (subject, article) = match pending.part {
            Part::Left => ("página esquerda", "na página esquerda"),
            Part::Right => ("página direita", "na página direita"),
            Part::Spread => ("lâmina", "na lâmina"),
        };
        let remaining = pending.remaining;
        let message = match pending.operation {
            ManualOperation::Move { .. } => format!(
                "Depois de mover a foto, restarão {remaining} {} {article}. Atualize o layout para essa quantidade ou mantenha a diagramação manual e escolha uma foto substituta.",
                if remaining == 1 { "foto" } else { "fotos" }
            ),
            ManualOperation::RemovePhotos { .. } => format!(
                "Depois de remover as fotos, restarão {remaining} {} {article}. Atualize o layout para essa quantidade ou mantenha a diagramação manual e escolha foto{} substituta{}.",
                if remaining == 1 { "foto" } else { "fotos" },
                if pending.operation.replacement_total() == 1 {
                    ""
                } else {
                    "s"
                },
                if pending.operation.replacement_total() == 1 {
                    ""
                } else {
                    "s"
                }
            ),
            ManualOperation::RemoveFrames { .. } => format!(
                "Apagar o quadro vazio deixará {} {}. Atualize o layout ou mantenha a diagramação manual e preencha o quadro com uma foto do álbum.",
                if remaining == 1 {
                    "1 foto".to_owned()
                } else {
                    format!("{remaining} fotos")
                },
                article
            ),
        };
        let total = pending.operation.replacement_total();
        let kind = match pending.operation {
            ManualOperation::Move { .. } => ManualChangeKind::MovePhoto,
            ManualOperation::RemovePhotos { .. } => ManualChangeKind::RemovePhotos,
            ManualOperation::RemoveFrames { .. } => ManualChangeKind::RemoveEmptyFrames,
        };
        let replacement_question = if total > 1 {
            format!(
                "Escolha a foto substituta {} de {total}.",
                pending.replacements.len() + 1
            )
        } else {
            "Escolha a foto substituta do álbum.".to_owned()
        };
        Some(ManualChangePrompt {
            kind,
            title: format!("Atualizar diagramação manual da {subject}?"),
            message,
            keep_label: match pending.operation {
                ManualOperation::RemoveFrames { .. } => if total == 1 {
                    "Manter layout e preencher quadro"
                } else {
                    "Manter layout e preencher quadros"
                }
                .to_owned(),
                _ => "Manter layout e substituir foto".to_owned(),
            },
            replacement_question,
            choosing_replacement: pending.choosing,
            replacement_number: pending.replacements.len() + 1,
            replacement_total: total,
        })
    }

    pub fn manual_change_options(&self) -> Vec<PhotoItem> {
        let (Some(pending), Some(session)) = (&self.manual_change, &self.session) else {
            return Vec::new();
        };
        let mut blocked = pending.operation.blocked();
        blocked.extend(pending.replacements.iter().copied());
        photo_list(session.project(), Filter::All)
            .into_iter()
            .filter(|photo| !blocked.contains(&photo.id))
            .collect()
    }

    pub(super) fn ask_manual_change(
        &mut self,
        operation: ManualOperation,
        part: Part,
        remaining: usize,
    ) {
        self.manual_change = Some(PendingManualChange {
            operation,
            part,
            remaining,
            replacements: Vec::new(),
            choosing: false,
        });
    }

    pub fn begin_manual_replacement(&mut self) -> bool {
        if self.manual_change_options().is_empty() {
            return false;
        }
        let Some(pending) = &mut self.manual_change else {
            return false;
        };
        pending.choosing = true;
        true
    }

    pub fn update_manual_layout(&mut self) -> bool {
        let Some(pending) = self.manual_change.take() else {
            return false;
        };
        let changed = self.commit_manual_change(&pending, None);
        if !changed {
            self.manual_change = Some(pending);
        }
        changed
    }

    pub fn accept_manual_replacement(&mut self, photo: PhotoId) -> bool {
        let valid = self
            .manual_change_options()
            .iter()
            .any(|option| option.id == photo);
        if !valid {
            return false;
        }
        let Some(pending) = &mut self.manual_change else {
            return false;
        };
        pending.replacements.push(photo);
        if pending.replacements.len() < pending.operation.replacement_total() {
            return false;
        }
        let Some(pending) = self.manual_change.take() else {
            return false;
        };
        let changed = self.commit_manual_change(&pending, Some(&pending.replacements));
        if !changed {
            self.manual_change = Some(pending);
        }
        changed
    }

    pub fn cancel_manual_change(&mut self) -> bool {
        self.manual_change.take().is_some()
    }

    fn commit_manual_change(
        &mut self,
        pending: &PendingManualChange,
        replacements: Option<&[PhotoId]>,
    ) -> bool {
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        let index = pending.operation.spread();
        let label = pending.operation.label();
        let operation = pending.operation.clone();
        let replacements = replacements.map(<[PhotoId]>::to_vec);
        let done = session.edit(&label, move |project| {
            if index >= project.spreads.len() {
                return Err(EditorError::NoFrame);
            }
            match operation {
            ManualOperation::Move { spread, frame, target, photo } => {
                let at = frame_index(project, spread, frame).ok_or(EditorError::NoFrame)?;
                if !matches!(project.spreads[spread].frames[at].content, FrameContent::Photo { photo: current, .. } if current == photo) {
                    return Err(EditorError::NoFrame);
                }
                match target {
                    CrossTarget::Frame { spread: to, frame: to_frame } => {
                        edits_cross::move_to_frame(project, (spread, at), (to, to_frame))?;
                    }
                    CrossTarget::Spread(to) => edits_cross::move_to_spread(project, (spread, at), to)?,
                }
                if let Some(replacements) = replacements {
                    replace_at(project, spread, frame, replacements[0])
                } else {
                    remove_photos(project, spread, &[at])
                }
            }
            ManualOperation::RemovePhotos { spread, frames, removed } => {
                let at = frame_indices(project, spread, &frames)?;
                if !frames.iter().zip(&removed).all(|(frame, photo)| {
                    frame_index(project, spread, *frame).is_some_and(|i| {
                        matches!(project.spreads[spread].frames[i].content, FrameContent::Photo { photo: current, .. } if current == *photo)
                    })
                }) {
                    return Err(EditorError::NoFrame);
                }
                if let Some(replacements) = replacements {
                    for (frame, replacement) in frames.iter().zip(replacements) {
                        replace_at(project, spread, *frame, replacement)?;
                    }
                    Ok(())
                } else {
                    remove_photos(project, spread, &at)
                }
            }
            ManualOperation::RemoveFrames { spread, frames, empty } => {
                let at = frame_indices(project, spread, &frames)?;
                if replacements.is_none() {
                    return remove_empty_frames(project, spread, &at);
                }
                let replacements = replacements.unwrap_or_default();
                for frame in frames.iter().filter(|id| !empty.contains(id)) {
                    let i = frame_index(project, spread, *frame).ok_or(EditorError::NoFrame)?;
                    project.spreads[spread].frames.remove(i);
                }
                for (frame, replacement) in empty.iter().zip(replacements) {
                    replace_at(project, spread, *frame, replacement)?;
                }
                Ok(())
            }
            }
        });
        if done.is_ok() {
            self.selected_frame = None;
            self.clear_frames();
        }
        done.is_ok()
    }
}

pub(super) fn ask_move(
    editor: &mut Editor,
    spread: usize,
    frame: usize,
    target: CrossTarget,
) -> Result<(), EditorError> {
    let project = editor
        .session
        .as_ref()
        .ok_or(EditorError::NoFrame)?
        .project();
    let source = project
        .spreads
        .get(spread)
        .and_then(|s| s.frames.get(frame))
        .ok_or(EditorError::NoFrame)?;
    let FrameContent::Photo { photo, .. } = &source.content else {
        return Err(EditorError::NoFrame);
    };
    let id = source.id;
    let photo = *photo;
    let (part, remaining) = remaining_in_part(project, spread, &[frame])?;
    editor.ask_manual_change(
        ManualOperation::Move {
            spread,
            frame: id,
            target,
            photo,
        },
        part,
        remaining,
    );
    Ok(())
}

pub(super) fn ask_remove_photos(
    editor: &mut Editor,
    spread: usize,
    frames: &[usize],
) -> Result<(), EditorError> {
    let project = editor
        .session
        .as_ref()
        .ok_or(EditorError::NoFrame)?
        .project();
    let picked = frame_ids_and_photos(project, spread, frames)?;
    let ids: Vec<_> = picked.iter().map(|(frame, _)| *frame).collect();
    let removed: Vec<_> = picked.iter().filter_map(|(_, photo)| *photo).collect();
    let (part, remaining) = remaining_in_part(project, spread, frames)?;
    editor.ask_manual_change(
        ManualOperation::RemovePhotos {
            spread,
            frames: ids,
            removed,
        },
        part,
        remaining,
    );
    Ok(())
}

pub(super) fn ask_remove_frames(
    editor: &mut Editor,
    spread: usize,
    frames: &[usize],
) -> Result<(), EditorError> {
    let project = editor
        .session
        .as_ref()
        .ok_or(EditorError::NoFrame)?
        .project();
    let picked = frame_ids_and_photos(project, spread, frames)?;
    let ids: Vec<_> = picked.iter().map(|(frame, _)| *frame).collect();
    let empty: Vec<_> = frames
        .iter()
        .filter_map(|i| project.spreads.get(spread)?.frames.get(*i))
        .filter(|frame| frame.content == FrameContent::Empty)
        .map(|frame| frame.id)
        .collect();
    let (part, remaining) = remaining_in_part(project, spread, frames)?;
    editor.ask_manual_change(
        ManualOperation::RemoveFrames {
            spread,
            frames: ids,
            empty,
        },
        part,
        remaining,
    );
    Ok(())
}

fn frame_ids_and_photos(
    project: &lamina_core::Project,
    spread: usize,
    frames: &[usize],
) -> Result<Vec<(FrameId, Option<PhotoId>)>, EditorError> {
    frames
        .iter()
        .map(|index| {
            let frame = project
                .spreads
                .get(spread)
                .and_then(|spread| spread.frames.get(*index))
                .ok_or(EditorError::NoFrame)?;
            let photo = match frame.content {
                FrameContent::Photo { photo, .. } => Some(photo),
                _ => None,
            };
            Ok((frame.id, photo))
        })
        .collect()
}

fn frame_index(project: &lamina_core::Project, spread: usize, frame: FrameId) -> Option<usize> {
    project
        .spreads
        .get(spread)?
        .frames
        .iter()
        .position(|f| f.id == frame)
}

fn frame_indices(
    project: &lamina_core::Project,
    spread: usize,
    frames: &[FrameId],
) -> Result<Vec<usize>, EditorError> {
    frames
        .iter()
        .map(|frame| frame_index(project, spread, *frame).ok_or(EditorError::NoFrame))
        .collect()
}

fn replace_at(
    project: &mut lamina_core::Project,
    spread: usize,
    frame: FrameId,
    photo: PhotoId,
) -> Result<(), EditorError> {
    project.photo(photo)?;
    let index = frame_index(project, spread, frame).ok_or(EditorError::NoFrame)?;
    project.spreads[spread].frames[index].content = FrameContent::Photo {
        photo,
        crop: lamina_core::Crop::default(),
    };
    Ok(())
}
