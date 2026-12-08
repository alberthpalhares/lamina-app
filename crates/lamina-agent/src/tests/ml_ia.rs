//! Fotos entre lâminas pela IA e na tela (spec ML, regras 13 e 14): `trocar_fotos` com
//! `lamina_b`, `mover_foto`, a mesma sequência pela janela e pela IA gravando o mesmo arquivo, e o
//! quadro de origem removido e decisões para uma origem manual (ML-B12 a ML-B14 e ML-B21).

use lamina_core::{FrameContent, Project};
use serde_json::json;

use super::common::Base;
use super::ia_common::{Lab, album_project};
use crate::agent::ToolError;
use crate::editor::CrossTarget;
use crate::motion::Tier;
use crate::{Editor, ImageSize, RollSource, export_project, render_spread_image};

fn photo_at(p: &Project, spread: usize, frame: usize) -> Option<u64> {
    match &p.spreads[spread].frames[frame].content {
        FrameContent::Photo { photo, .. } => Some(photo.get()),
        _ => None,
    }
}

#[test]
fn ml_b12_ia_troca_fotos_entre_laminas() {
    let base = Base::with_photos(30, (600, 400));
    let (mut lab, _) = Lab::opened(&base, false);
    let (a, b) = (photo_at(lab.project(), 2, 0), photo_at(lab.project(), 4, 1));
    let reply = lab.ok(
        "trocar_fotos",
        json!({ "lamina": 3, "quadro_a": 1, "lamina_b": 5, "quadro_b": 2 }),
    );
    assert_eq!(
        (photo_at(lab.project(), 2, 0), photo_at(lab.project(), 4, 1)),
        (b, a)
    );
    assert_eq!(reply.data["laminas"].as_array().map(Vec::len), Some(2));
    assert_eq!(
        lab.labels().last().map(String::as_str),
        Some("IA: Trocar fotos · lâminas 3 e 5")
    );
    // Sem `lamina_b`, como sempre (IA-B6).
    lab.ok(
        "trocar_fotos",
        json!({ "lamina": 2, "quadro_a": 1, "quadro_b": 2 }),
    );
    assert_eq!(
        lab.labels().last().map(String::as_str),
        Some("IA: Trocar fotos · lâmina 2")
    );
}

#[test]
fn ml_b13_ia_move_uma_foto_e_grava_o_mesmo_arquivo_que_a_janela() {
    let base = Base::with_photos(30, (600, 400));
    let (mut lab, file) = Lab::opened(&base, false);
    // Esvazia o quadro 2 da lâmina 5, para o mover encher (tirar_foto agora leva o quadro junto,
    // spec FQ, regra 3).
    let cleared = lab
        .editor
        .session_mut()
        .unwrap()
        .edit("Esvaziar", |p| crate::edits::clear_frame(p, 4, 1));
    cleared.unwrap();
    let a = photo_at(lab.project(), 2, 1);
    lab.ok(
        "mover_foto",
        json!({ "lamina": 3, "quadro": 2, "para_lamina": 5, "para_quadro": 2 }),
    );
    assert_eq!(photo_at(lab.project(), 4, 1), a);
    assert!(
        lab.project().spreads[2]
            .frames
            .iter()
            .all(|frame| frame.content != FrameContent::Empty)
    );
    assert!(
        lamina_editor::edits::spread_photos(lab.project(), 2)
            .iter()
            .all(|photo| Some(photo.get()) != a)
    );
    lab.ok(
        "mover_foto",
        json!({ "lamina": 3, "quadro": 1, "para_lamina": 5 }),
    );
    let labels = lab.labels();
    assert_eq!(
        labels[labels.len() - 2..],
        [
            "IA: Mover foto · lâmina 3 → 5",
            "IA: Mover foto · lâmina 3 → 5"
        ]
    );
    let before = lab.project().clone();
    // Uma origem vazia continua sendo recusada, sem alterar o álbum.
    lab.editor
        .session_mut()
        .unwrap()
        .edit("Esvaziar", |p| crate::edits::clear_frame(p, 2, 0))
        .unwrap();
    let empty_before = lab.project().clone();
    let empty = lab
        .call(
            "mover_foto",
            json!({ "lamina": 3, "quadro": 1, "para_lamina": 5 }),
        )
        .unwrap_err();
    assert!(matches!(
        empty,
        ToolError::NothingToMove {
            spread: 3,
            frame: 1
        }
    ));
    assert_eq!(
        empty.to_string(),
        "O quadro 1 da lâmina 3 está vazio; não há foto para mover."
    );
    assert_eq!(lab.project(), &empty_before, "a recusa preserva o álbum");
    lab.ok("desfazer", json!({}));
    assert_eq!(lab.project(), &before, "o fixture volta ao estado original");
    // Um texto na lâmina 3 não sai do lugar.
    lab.ok(
        "adicionar_texto",
        json!({ "lamina": 3, "pagina": "esquerda", "texto": "Festa" }),
    );
    let text = lab.project().spreads[2].frames.len();
    let err = lab
        .call(
            "mover_foto",
            json!({ "lamina": 3, "quadro": text, "para_lamina": 5 }),
        )
        .unwrap_err();
    assert!(matches!(err, ToolError::TextFrame { spread: 3, .. }));
    lab.ok("desfazer", json!({}));
    assert_eq!(
        lab.project().spreads,
        before.spreads,
        "a recusa não mudou nada"
    );
    lab.ok("salvar_album", json!({}));
    let by_ia = std::fs::read(&file).unwrap();

    // A mesma sequência pela janela (o editor).
    let mut editor = Editor::new();
    editor.adopt(album_project(&base));
    let cleared = editor
        .session_mut()
        .unwrap()
        .edit("Esvaziar", |p| crate::edits::clear_frame(p, 4, 1));
    cleared.unwrap();
    assert!(editor.go_to_spread(2));
    assert!(editor.move_photo(
        1,
        CrossTarget::Frame {
            spread: 4,
            frame: 1
        }
    ));
    assert!(editor.move_photo(0, CrossTarget::Spread(4)));
    let saved = base.path("janela.lamina");
    editor.session_mut().unwrap().save_as(&saved).unwrap();
    let by_window = std::fs::read(&saved).unwrap();
    assert!(by_ia == by_window, "o .lamina da IA e o da janela diferem");
}

#[test]
fn ml_b14_origem_vazia_na_tela_e_nao_no_papel() {
    let base = Base::with_photos(30, (600, 400));
    let mut editor = Editor::new();
    editor.adopt(album_project(&base));
    editor.go_to_spread(2);
    let source = editor.session().unwrap().project().spreads[2].frames[1].id;
    assert!(editor.move_photo(1, CrossTarget::Spread(4)));
    let moved = editor.session().unwrap().project().clone();
    assert!(
        moved.spreads[2]
            .frames
            .iter()
            .all(|frame| frame.id != source)
    );
    assert!(
        moved.spreads[2]
            .frames
            .iter()
            .all(|frame| frame.content != FrameContent::Empty)
    );
    // Na vista e na exportação, a origem tem o novo layout e nenhum quadro vazio.
    let view = crate::spread_view(
        &moved,
        2,
        crate::Area {
            width: 1.0,
            height: 1.0,
            margin: 0.0,
        },
        &[],
    )
    .unwrap();
    assert!(
        view.frames
            .iter()
            .all(|frame| !matches!(frame.kind, crate::FrameKind::Empty))
    );
    let warnings = editor.session().unwrap().warnings_for(2);
    assert!(
        warnings.iter().all(|w| !w.to_string().contains("vazio")),
        "{warnings:?}"
    );
    // A miniatura do rolo renderiza a origem refluída, sem X de placeholder.
    let source = RollSource::new(&moved, 2, &base.cache(), Tier::Small);
    let size = ImageSize {
        width: 384,
        shown: 384.0,
    };
    render_spread_image(&moved, (2, size), &source, &[]).unwrap();
    // A exportação contém a mesma composição de uma remoção seguida de reflow da origem.
    let mut expected = album_project(&base);
    crate::edits_cross::move_to_spread(&mut expected, (2, 1), 4).unwrap();
    lamina_editor::edits::remove_photos(&mut expected, 2, &[1]).unwrap();
    let options = lamina_export::ExportOptions::default();
    let one = export_project(&moved, &base.path("a"), &options, &|_, _| {}).unwrap();
    let two = export_project(&expected, &base.path("b"), &options, &|_, _| {}).unwrap();
    let read = |r: &lamina_export::ExportReport| {
        r.files
            .iter()
            .map(|f| std::fs::read(f).unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(read(&one), read(&two));
}

#[test]
fn ml_b21_ia_pede_decisao_para_origem_manual() {
    let base = Base::with_photos(30, (600, 400));
    let (mut update, _) = Lab::opened(&base, false);
    update
        .editor
        .session_mut()
        .unwrap()
        .edit("Manual", |p| {
            p.spreads[2].manual = true;
            Ok::<(), lamina_editor::EditorError>(())
        })
        .unwrap();
    let before = update.project().clone();
    let missing = update
        .call(
            "mover_foto",
            json!({ "lamina": 3, "quadro": 1, "para_lamina": 5 }),
        )
        .unwrap_err();
    assert!(matches!(
        missing,
        ToolError::ManualOriginChoiceRequired { spread: 3 }
    ));
    assert_eq!(update.project(), &before);
    update.ok(
        "mover_foto",
        json!({
            "lamina": 3,
            "quadro": 1,
            "para_lamina": 5,
            "decisao_origem_manual": "atualizar_layout"
        }),
    );
    assert!(
        update.project().spreads[2]
            .frames
            .iter()
            .all(|frame| frame.content != FrameContent::Empty)
    );
    assert!(!update.project().spreads[2].manual);

    let (mut keep, _) = Lab::opened(&base, false);
    keep.editor
        .session_mut()
        .unwrap()
        .edit("Manual", |p| {
            p.spreads[2].manual = true;
            Ok::<(), lamina_editor::EditorError>(())
        })
        .unwrap();
    let old_frame = keep.project().spreads[2].frames[0].clone();
    let moved = photo_at(keep.project(), 2, 0).unwrap();
    let replacement = keep
        .project()
        .photos
        .iter()
        .find(|photo| photo.id.get() != moved)
        .unwrap()
        .id
        .get();
    keep.ok(
        "mover_foto",
        json!({
            "lamina": 3,
            "quadro": 1,
            "para_lamina": 5,
            "decisao_origem_manual": "manter_layout",
            "foto_substituta": replacement
        }),
    );
    let source = keep.project().spreads[2]
        .frames
        .iter()
        .find(|frame| frame.id == old_frame.id)
        .unwrap();
    assert_eq!(source.rect, old_frame.rect);
    assert!(
        matches!(source.content, FrameContent::Photo { photo, .. } if photo.get() == replacement)
    );
    assert!(keep.project().spreads[2].manual);
    assert!(
        lamina_editor::edits::spread_photos(keep.project(), 4)
            .iter()
            .any(|photo| photo.get() == moved)
    );
}
