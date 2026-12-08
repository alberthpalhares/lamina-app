//! Apagar fotos da lâmina (spec FQ, regra 3): a foto sai com o quadro e a parte da lâmina onde
//! ela estava ganha a 1ª opção do motor para as fotos que restaram.

use lamina_core::{Frame, FrameContent, Project, RelRect};
use lamina_layout::{LayoutOptions, layout_options};

use crate::EditorError;
use crate::suggestions::{Part, Selection, apply, crosses_spine, on_part, selection};

/// Tira as fotos dos quadros `frames` da lâmina `index`, com os quadros. Se as fotos estavam
/// numa página só (e nada passa da lombada), só aquela página muda; senão, a lâmina inteira.
/// Sem foto na parte, ela fica em branco: os textos ficam (spec FQ, regras 3 e 4).
pub fn remove_photos(
    project: &mut Project,
    index: usize,
    frames: &[usize],
) -> Result<(), EditorError> {
    let spread = project.spreads.get(index).ok_or(EditorError::NoFrame)?;
    let mut picked = frames.to_vec();
    picked.sort_unstable();
    picked.dedup();
    let rects = picked
        .iter()
        .map(|f| spread.frames.get(*f).map(|fr| fr.rect))
        .collect::<Option<Vec<RelRect>>>()
        .ok_or(EditorError::NoFrame)?;
    let crossing = spread
        .frames
        .iter()
        .any(|f| matches!(f.content, FrameContent::Photo { .. }) && crosses_spine(&f.rect));
    let part = part_of(&rects, crossing);
    remove_and_reflow(project, index, &picked, part)
}

/// Apaga quadros vazios (e textos selecionados junto com eles) e arranja as fotos da página.
pub(crate) fn remove_empty_frames(
    project: &mut Project,
    index: usize,
    frames: &[usize],
) -> Result<(), EditorError> {
    let spread = project.spreads.get(index).ok_or(EditorError::NoFrame)?;
    let mut picked = frames.to_vec();
    picked.sort_unstable();
    picked.dedup();
    let rects = picked
        .iter()
        .map(|f| spread.frames.get(*f).map(|fr| fr.rect))
        .collect::<Option<Vec<RelRect>>>()
        .ok_or(EditorError::NoFrame)?;
    let has_empty = picked
        .iter()
        .any(|f| spread.frames[*f].content == FrameContent::Empty);
    let crossing = spread
        .frames
        .iter()
        .any(|f| matches!(f.content, FrameContent::Photo { .. }) && crosses_spine(&f.rect));
    let part = part_of(&rects, crossing);
    for f in picked.iter().rev() {
        project.spreads[index].frames.remove(*f);
    }
    if has_empty {
        remove_empty_on_part(project, index, part);
        reflow(project, index, part)?;
    }
    Ok(())
}

/// Parte da lâmina afetada e quantas fotos sobram depois de tirar os quadros indicados.
pub(crate) fn remaining_in_part(
    project: &Project,
    index: usize,
    frames: &[usize],
) -> Result<(Part, usize), EditorError> {
    let spread = project.spreads.get(index).ok_or(EditorError::NoFrame)?;
    let rects = frames
        .iter()
        .map(|f| spread.frames.get(*f).map(|fr| fr.rect))
        .collect::<Option<Vec<RelRect>>>()
        .ok_or(EditorError::NoFrame)?;
    let crossing = spread
        .frames
        .iter()
        .any(|f| matches!(f.content, FrameContent::Photo { .. }) && crosses_spine(&f.rect));
    let part = part_of(&rects, crossing);
    let removed = frames
        .iter()
        .filter(|f| {
            spread.frames.get(**f).is_some_and(|frame| {
                matches!(frame.content, FrameContent::Photo { .. }) && on_part(&frame.rect, part)
            })
        })
        .count();
    let total = spread
        .frames
        .iter()
        .filter(|frame| {
            matches!(frame.content, FrameContent::Photo { .. }) && on_part(&frame.rect, part)
        })
        .count();
    Ok((part, total.saturating_sub(removed)))
}

/// Tira os quadros da edição e aplica a primeira opção, preservando a geometria se ela já for
/// uma opção compatível para as fotos que ficaram.
fn remove_and_reflow(
    project: &mut Project,
    index: usize,
    frames: &[usize],
    part: Part,
) -> Result<(), EditorError> {
    for frame in frames.iter().rev() {
        project
            .spreads
            .get_mut(index)
            .and_then(|spread| spread.frames.get(*frame))
            .ok_or(EditorError::NoFrame)?;
        project.spreads[index].frames.remove(*frame);
    }
    remove_empty_on_part(project, index, part);
    reflow(project, index, part)
}

fn remove_empty_on_part(project: &mut Project, index: usize, part: Part) {
    if let Some(spread) = project.spreads.get_mut(index) {
        spread
            .frames
            .retain(|frame| !(frame.content == FrameContent::Empty && on_part(&frame.rect, part)));
    }
}

fn reflow(project: &mut Project, index: usize, part: Part) -> Result<(), EditorError> {
    let spread = project.spreads.get_mut(index).ok_or(EditorError::NoFrame)?;
    spread.manual = false;
    spread.model = None;
    let Ok(sel) = selection(project, index, part) else {
        return Ok(());
    };
    // A remoção só precisa da lista na ordem; não calcula as reordenações mostradas na janela.
    let options = layout_options(
        &project.spec,
        sel.active,
        &sel.aspects,
        &LayoutOptions {
            gap: sel.gap,
            mounting: project.mounting,
            reordered: false,
            window: true,
            ..LayoutOptions::default()
        },
    )?
    .in_order;
    if options
        .iter()
        .any(|candidate| fits(project, index, part, &sel, candidate))
    {
        return Ok(());
    }
    if let Some(first) = options.first() {
        let preserved: Vec<Frame> = project.spreads[index]
            .frames
            .iter()
            .filter(|frame| {
                let selected_photo = matches!(&frame.content, FrameContent::Photo { photo, .. }
                    if sel.photos.contains(photo) && on_part(&frame.rect, part));
                !selected_photo && !(sel.whole && frame.content == FrameContent::Empty)
            })
            .cloned()
            .collect();
        apply(project, index, &sel, first)?;
        let spread = &mut project.spreads[index];
        let mut restored = vec![false; spread.frames.len()];
        for original in preserved {
            if let Some(at) = spread.frames.iter().enumerate().position(|(i, frame)| {
                !restored[i] && frame.rect == original.rect && frame.content == original.content
            }) {
                restored[at] = true;
                spread.frames[at] = original;
            }
        }
    }
    Ok(())
}

fn fits(
    project: &Project,
    index: usize,
    part: Part,
    selection: &Selection,
    candidate: &lamina_layout::LayoutCandidate,
) -> bool {
    let Some(spread) = project.spreads.get(index) else {
        return false;
    };
    let actual: Vec<_> = spread
        .frames
        .iter()
        .filter(|frame| {
            matches!(frame.content, FrameContent::Photo { .. }) && on_part(&frame.rect, part)
        })
        .collect();
    if actual.len() != selection.photos.len() || candidate.frames.len() != selection.photos.len() {
        return false;
    }
    let (width, height) = (
        project.spec.trim_rect().width.get(),
        project.spec.trim_rect().height.get(),
    );
    let mut matched = vec![false; actual.len()];
    selection.photos.iter().zip(&candidate.frames).all(|(photo, rect)| {
        let found = actual.iter().enumerate().position(|(i, frame)| {
            !matched[i]
                && matches!(frame.content, FrameContent::Photo { photo: current, .. } if current == *photo)
                && (frame.rect.x() - rect.x()).abs() * width <= 0.1
                && (frame.rect.y() - rect.y()).abs() * height <= 0.1
                && (frame.rect.width() - rect.width()).abs() * width <= 0.1
                && (frame.rect.height() - rect.height()).abs() * height <= 0.1
        });
        if let Some(i) = found {
            matched[i] = true;
            true
        } else {
            false
        }
    })
}

/// A página onde estão todos os quadros, ou a lâmina inteira.
fn part_of(rects: &[RelRect], crossing: bool) -> Part {
    if crossing {
        return Part::Spread;
    }
    [Part::Left, Part::Right]
        .into_iter()
        .find(|p| rects.iter().all(|r| on_part(r, *p)))
        .unwrap_or(Part::Spread)
}
