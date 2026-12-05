//! A sessão conserva a pasta de aprovação escolhida, separada da pasta de impressão (spec AC).

use std::path::Path;

use crate::Session;
use lamina_core::{AlbumSpec, Dpi, Mm, Project};

fn album(name: &str) -> Project {
    let spec =
        AlbumSpec::new(Mm::from_cm(20.0), Mm::from_cm(20.0), Dpi::new(100).unwrap()).unwrap();
    let mut project = Project::new(name, spec);
    project.add_spread();
    project
}

#[test]
fn ac_b32_pasta_por_album() {
    let dir = tempfile::tempdir().unwrap();
    let (a, b) = (dir.path().join("a"), dir.path().join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let first = Session::new_unsaved(album("Primeiro"))
        .save_as(&a.join("Primeiro.lamina"))
        .unwrap();
    let second = Session::new_unsaved(album("Segundo"))
        .save_as(&b.join("Segundo.lamina"))
        .unwrap();
    let mut session = Session::open(&first).unwrap();
    assert_eq!(session.approval_folder(), a.join("aprovacao-cliente"));
    let chosen = dir.path().join("escolhida");
    session.set_approval_folder(&chosen);
    assert_eq!(session.approval_folder(), chosen);
    let session = Session::open(&second).unwrap();
    assert_eq!(session.approval_folder(), b.join("aprovacao-cliente"));
}

#[test]
fn aa_b5_separa_saida_de_impressao() {
    let mut session = Session::new_unsaved(album("Festa"));
    session.set_export_folder(Path::new("impressao"));
    assert!(session.approval_folder().ends_with("aprovacao-cliente"));
}
