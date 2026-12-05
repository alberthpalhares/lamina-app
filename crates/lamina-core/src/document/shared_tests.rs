use crate::{AlbumSpec, Dpi, History, Mm, Project, Rgb, Shared};

#[test]
fn historico_compartilha_e_separa_foto_e_lamina_ao_editar() {
    let spec = AlbumSpec::new(Mm(300.0), Mm(300.0), Dpi::new(300).unwrap()).unwrap();
    let mut project = Project::new("teste", spec);
    project.add_photo("a.jpg", 6000, 4000);
    project.add_photo("b.jpg", 6000, 4000);
    let spread = project.add_spread();
    let mut history = History::new(project);

    let old_photo = history.present().photos[0].clone();
    let untouched_photo = history.present().photos[1].clone();
    let old_spread = history.present().spreads[0].clone();
    let old_background = old_spread.background;
    let before_json = history.present().to_json().unwrap();

    history.apply("Editar foto e lâmina", |project| {
        project.photos[0].width_px = 5000;
        project.spread_mut(spread).unwrap().background = Rgb::BLACK;
    });

    assert!(!old_photo.ptr_eq(&history.present().photos[0]));
    assert!(untouched_photo.ptr_eq(&history.present().photos[1]));
    assert!(!old_spread.ptr_eq(&history.present().spreads[0]));
    assert_eq!(old_photo.width_px, 6000);
    assert_eq!(old_spread.background, old_background);
    assert_eq!(history.present().photos[0].width_px, 5000);

    let after_json = history.present().to_json().unwrap();
    let json: serde_json::Value = serde_json::from_str(&after_json).unwrap();
    assert!(json["photos"].is_array());
    assert!(json["spreads"].is_array());
    let decoded = Project::from_json(&after_json).unwrap();
    assert_eq!(decoded, *history.present());

    history.undo();
    assert_eq!(history.present().to_json().unwrap(), before_json);
    history.redo();
    assert_eq!(history.present().to_json().unwrap(), after_json);
}

#[test]
fn valor_compartilhado_serializa_com_a_mesma_forma_do_valor() {
    let shared = Shared::new(String::from("texto"));
    assert_eq!(serde_json::to_string(&shared).unwrap(), "\"texto\"");
}
