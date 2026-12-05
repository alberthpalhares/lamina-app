//! Cenários BDD da extração do domínio de aprovação (spec A3).

use std::fs;

use lamina_core::{FrameContent, RelRect};
use lamina_editor::{Cache, EditorError};
use lamina_export::{ProjectFileError, WarningKind};

use super::ac::{album, cache};
use crate::{
    ApprovalForm, ApprovalStore, check_approval, generate_approval, generate_approval_and_finish,
};

#[test]
fn aa_b1_cria_formulario_com_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(crate::APPROVAL_FILE);
    let mut store = ApprovalStore::load(&file);
    store.data.watermark_on = true;
    store.data.watermark_text = "Estúdio".to_owned();
    store.data.whatsapp = "+55 11 99999-9999".to_owned();
    store.data.email = "estudio@exemplo.com".to_owned();
    store.save().unwrap();

    let project = album("Festa");
    let saved = ApprovalStore::load(&file);
    let form = ApprovalForm::new(&saved.data, &project);
    assert!(form.jpg && form.html && form.all_spreads && form.number);
    assert!(form.watermark_on);
    assert_eq!(form.watermark_text, "Estúdio");
    assert_eq!(form.client_name, "Festa");
    assert_eq!(form.whatsapp, "+55 11 99999-9999");
    assert_eq!(form.email, "estudio@exemplo.com");
}

#[test]
fn aa_b2_confere_sem_gravar() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("saida");
    fs::create_dir_all(&folder).unwrap();
    let old = b"arquivo anterior";
    fs::write(folder.join("web-lamina-01.jpg"), old).unwrap();
    let mut project = album("Festa");
    let spread = project.spreads[0].id;
    project
        .add_frame(
            spread,
            RelRect::new(0.1, 0.1, 0.2, 0.2).unwrap(),
            FrameContent::Empty,
        )
        .unwrap();
    let form = ApprovalForm::new(&ApprovalStore::default().data, &project);

    let check = check_approval(&project, &folder, &form.options(false)).unwrap();

    assert_eq!(check.existing, ["web-lamina-01.jpg"]);
    assert_eq!(check.warnings.len(), 1);
    assert!(matches!(check.warnings[0].kind, WarningKind::EmptyFrame));
    assert_eq!(fs::read(folder.join("web-lamina-01.jpg")).unwrap(), old);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
}

#[test]
fn aa_b3_preserva_arquivos_web() {
    let dir = tempfile::tempdir().unwrap();
    let project = album("Festa");
    let mut form = ApprovalForm::new(&ApprovalStore::default().data, &project);
    form.whatsapp = "+55 11 99999-9999".to_owned();
    form.email = "estudio@exemplo.com".to_owned();
    let folder = dir.path().join("web");

    let report = generate_approval(
        &project,
        &folder,
        &form.options(false),
        &cache(dir.path()),
        &|_, _| {},
    )
    .unwrap();

    let names: Vec<_> = report
        .files
        .iter()
        .map(|file| file.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["web-lamina-01.jpg", "Festa-aprovacao.html"]);
    let total: u64 = report
        .files
        .iter()
        .map(|file| fs::metadata(file).unwrap().len())
        .sum();
    assert_eq!(report.bytes, total);
    let html = fs::read_to_string(&report.files[1]).unwrap();
    assert!(html.contains(&format!("\"codigo\":\"{}\"", report.code)));
    assert!(html.contains("\"whatsapp\":\"5511999999999\""));
    assert!(html.contains("\"email\":\"estudio@exemplo.com\""));
}

#[test]
fn aa_b4_nao_grava_preferencia_com_erro() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(crate::APPROVAL_FILE);
    let mut saved = ApprovalStore::load(&file);
    saved.data.watermark_text = "Antigo".to_owned();
    saved.save().unwrap();
    let before = fs::read(&file).unwrap();

    let mut project = album("Festa");
    let missing = dir.path().join("sumiu.jpg");
    let photo = project.add_photo(&missing, 600, 400);
    let spread = project.spreads[0].id;
    project
        .add_frame(
            spread,
            RelRect::new(0.1, 0.1, 0.5, 0.5).unwrap(),
            FrameContent::Photo {
                photo,
                crop: lamina_core::Crop::default(),
            },
        )
        .unwrap();
    let mut form = ApprovalForm::new(&saved.data, &project);
    form.watermark_text = "Novo".to_owned();
    let result = generate_approval_and_finish(
        &project,
        &dir.path().join("web"),
        &form.options(false),
        &Cache::new(dir.path().join("cache")),
        ApprovalStore::load(&file),
        form.data(),
        &|_, _| {},
    );

    assert!(matches!(
        result,
        Err(EditorError::File(ProjectFileError::MissingPhoto { .. }))
    ));
    assert_eq!(fs::read(file).unwrap(), before);
}
