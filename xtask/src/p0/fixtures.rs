use std::path::Path;

use lamina_core::{AlbumSpec, Crop, Dpi, FrameContent, Mm, Project, RelRect, Rgb, TextBox};

pub(super) fn photo_album(folder: &Path, total: usize, missing: bool) -> Result<Project, String> {
    let photos = if missing {
        folder.join("nao-encontradas")
    } else {
        folder.join("fotos-1000")
    };
    photo_album_from(total, &photos, 600)
}

pub(super) fn photo_album_from(
    total: usize,
    photos: &Path,
    long_side: u32,
) -> Result<Project, String> {
    let cm30 = Mm::from_cm(30.0);
    let dpi = Dpi::new(300).map_err(|e| e.to_string())?;
    let spec = AlbumSpec::new(cm30, cm30, dpi).map_err(|e| e.to_string())?;
    let mut project = Project::new("Base de desempenho P0", spec);
    for index in 0..total {
        let name = format!("grande{index:04}.jpg");
        let (width, height) = if index % 4 == 3 {
            (long_side * 2 / 3, long_side)
        } else {
            (long_side, long_side * 2 / 3)
        };
        let photo = project.add_photo(photos.join(name), width, height);
        if index % 4 == 0 {
            project.add_spread();
        }
        let spread_index = index / 4;
        let spread = project.spreads[spread_index].id;
        let slot = index % 4;
        let x = if slot % 2 == 0 { 0.03 } else { 0.52 };
        let y = if slot < 2 { 0.04 } else { 0.53 };
        let rect = RelRect::new(x, y, 0.45, 0.43).map_err(|e| e.to_string())?;
        project
            .add_frame(
                spread,
                rect,
                FrameContent::Photo {
                    photo,
                    crop: Crop::default(),
                },
            )
            .map_err(|e| e.to_string())?;
    }
    Ok(project)
}

pub(super) fn text_album() -> Result<Project, String> {
    let cm30 = Mm::from_cm(30.0);
    let dpi = Dpi::new(300).map_err(|e| e.to_string())?;
    let spec = AlbumSpec::new(cm30, cm30, dpi).map_err(|e| e.to_string())?;
    let mut project = Project::new("Base de latência P0", spec);
    for index in 0..20 {
        let spread = project.add_spread();
        let mut text = TextBox::new(Rgb::BLACK);
        text.text = format!("Texto de medição {index:02}");
        let rect = RelRect::new(0.1, 0.2, 0.8, 0.6).map_err(|e| e.to_string())?;
        project
            .add_frame(spread, rect, FrameContent::Text(text))
            .map_err(|e| e.to_string())?;
    }
    Ok(project)
}

pub(super) fn create_fixtures(folder: &Path) -> Result<(), String> {
    if folder.exists()
        && std::fs::read_dir(folder)
            .map_err(|e| e.to_string())?
            .next()
            .is_some()
    {
        return Err(format!(
            "{} não está vazia; escolha uma pasta vazia",
            folder.display()
        ));
    }
    for name in [
        "album-1000-fotos.lamina",
        "album-1000-ausentes.lamina",
        "album-1000-memoria-24mp.lamina",
        "album-20-textos.lamina",
    ] {
        if folder.join(name).exists() {
            return Err(format!(
                "{} já existe; escolha uma pasta vazia",
                folder.display()
            ));
        }
    }
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let photos = folder.join("fotos-1000");
    super::super::fotos::write_large(&photos, 1_000, 600)?;
    let album = photo_album(folder, 1_000, false)?;
    lamina_export::save_project(&album, folder, "album-1000-fotos.lamina")
        .map_err(|e| e.to_string())?;
    let missing = photo_album(folder, 1_000, true)?;
    lamina_export::save_project(&missing, folder, "album-1000-ausentes.lamina")
        .map_err(|e| e.to_string())?;
    let memory_photos = folder.join("fotos-1000-24mp");
    super::super::fotos::write_large(&memory_photos, 1_000, 6_000)?;
    let memory = photo_album_from(1_000, &memory_photos, 6_000)?;
    lamina_export::save_project(&memory, folder, "album-1000-memoria-24mp.lamina")
        .map_err(|e| e.to_string())?;
    let texts = text_album()?;
    lamina_export::save_project(&texts, folder, "album-20-textos.lamina")
        .map_err(|e| e.to_string())?;
    Ok(())
}
