//! Coleta manual P0-B2, fora do `verify` de rotina: exportação de 40 lâminas com fotos de 24 MP.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use image::RgbaImage;
use lamina_core::{AlbumSpec, Crop, Dpi, FrameContent, Mm, Photo, Project, RelRect};
use lamina_export::{ExportOptions, export};

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

const SIZE: (u32, u32) = (6_000, 4_000);
const SPREADS: usize = 40;
const PHOTOS_PER_SPREAD: usize = 6;

fn album() -> Project {
    let spec = AlbumSpec::new(Mm::from_cm(30.0), Mm::from_cm(30.0), Dpi::new(300).unwrap())
        .unwrap()
        .with_bleed(Mm(3.0))
        .unwrap();
    let mut project = Project::new("Base de exportação P0", spec);
    for spread_index in 0..SPREADS {
        let spread = project.add_spread();
        for photo_index in 0..PHOTOS_PER_SPREAD {
            let photo = project.add_photo(
                format!("s{spread_index:02}-f{photo_index}.jpg"),
                SIZE.0,
                SIZE.1,
            );
            let column = photo_index % 2;
            let row = photo_index / 2;
            let x = if column == 0 { 0.03 } else { 0.52 };
            let y = match row {
                0 => 0.03,
                1 => 0.35,
                _ => 0.67,
            };
            let rect = RelRect::new(x, y, 0.45, 0.29).unwrap();
            project
                .add_frame(
                    spread,
                    rect,
                    FrameContent::Photo {
                        photo,
                        crop: Crop::default(),
                    },
                )
                .unwrap();
        }
    }
    project
}

/// Rode três vezes com `cargo test -p lamina-export --release --test p0_memoria
/// p0_b2_registra_pico_exportacao_40_laminas -- --ignored --exact --nocapture`.
#[test]
#[ignore = "coleta manual de três rodadas da base P0"]
fn p0_b2_registra_pico_exportacao_40_laminas() {
    let _profiler = dhat::Profiler::builder().testing().build();
    let project = album();
    let dir = tempfile::tempdir().unwrap();
    let source = |_: &Photo, _: (u32, u32)| {
        Ok(Arc::new(RgbaImage::from_pixel(
            SIZE.0,
            SIZE.1,
            image::Rgba([90, 120, 150, 255]),
        )))
    };
    let report = export(
        &project,
        dir.path(),
        &source,
        &ExportOptions::default(),
        &|_, _| {},
    )
    .unwrap();
    assert_eq!(report.files.len(), SPREADS);
    let peak = u64::try_from(dhat::HeapStats::get().max_bytes).unwrap();
    println!("P0-B2 pico_dhat_bytes={peak} lâminas={SPREADS} fotos_por_lâmina={PHOTOS_PER_SPREAD}");
}
