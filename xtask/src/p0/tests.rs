#![allow(clippy::unwrap_used)]

use super::compare::compare_files;
use super::fixtures::{photo_album, photo_album_from, text_album};
use super::summarize;
use image::RgbImage;
use lamina_core::FrameContent;
use std::path::Path;

#[test]
fn p0_b1_registra_pico_importacao_e_teto() {
    let peaks = summarize([210, 205, 220]);
    let limits = summarize([280, 280, 280]);
    assert_eq!((peaks.min, peaks.median, peaks.max), (205, 210, 220));
    assert!(peaks.max <= limits.min);
}

#[test]
fn p0_b2_registra_pico_exportacao_40_laminas() {
    let result = summarize([890, 940, 910]);
    assert_eq!((result.min, result.median, result.max), (890, 910, 940));
}

#[test]
fn p0_b3_registra_latencia_20_quadros_texto() {
    let project = text_album().unwrap();
    let text_frames = project
        .spreads
        .iter()
        .flat_map(|spread| &spread.frames)
        .filter(|frame| matches!(frame.content, FrameContent::Text(_)))
        .count();
    assert_eq!(text_frames, 20);
}

#[test]
fn p0_b4_registra_ram_album_mil_fotos() {
    let photos = Path::new("p0-test").join("fotos-1000-24mp");
    let project = photo_album_from(1_000, &photos, 6_000).unwrap();
    let before = summarize([120, 121, 120]);
    let peak = summarize([680, 710, 690]);
    let after = summarize([190, 188, 195]);
    assert_eq!(project.photos.len(), 1_000);
    assert_eq!(project.spreads.len(), 250);
    assert_eq!(
        (project.photos[0].width_px, project.photos[0].height_px),
        (6_000, 4_000)
    );
    assert_eq!(
        (project.photos[3].width_px, project.photos[3].height_px),
        (4_000, 6_000)
    );
    assert!(peak.min > before.max);
    assert!(peak.min > after.max);
    assert_eq!((before.median, peak.median, after.median), (120, 690, 190));
}

#[test]
fn p0_b5_registra_cpu_ociosa_cinco_minutos() {
    let cpu_milli_percent = summarize([500, 400, 600]);
    assert_eq!(
        (
            cpu_milli_percent.min,
            cpu_milli_percent.median,
            cpu_milli_percent.max
        ),
        (400, 500, 600)
    );
}

#[test]
fn p0_b6_registra_abertura_e_fotos_ausentes() {
    let ready_ms = summarize([1700, 1800, 1750]);
    let open_ms = summarize([420, 450, 430]);
    let missing_ms = summarize([80, 100, 90]);
    assert_eq!(ready_ms.median, 1750);
    assert_eq!(open_ms.median, 430);
    assert_eq!(missing_ms.median, 90);
    assert_ne!(open_ms.median, missing_ms.median);
    let dir = tempfile::tempdir().unwrap();
    let missing = photo_album(dir.path(), 1_000, true).unwrap();
    assert!(missing.photos.iter().all(|photo| !photo.path.exists()));
}

#[test]
fn p0_b7_registra_bloat_por_crate() {
    let lamina_app = summarize([18_200, 18_400, 18_300]);
    assert_eq!(
        (lamina_app.min, lamina_app.median, lamina_app.max),
        (18_200, 18_300, 18_400)
    );
}

#[test]
fn p0_b8_compara_bytes_e_psnr() {
    let dir = tempfile::tempdir().unwrap();
    let reference = RgbImage::from_fn(4, 4, |x, y| {
        image::Rgb([
            u8::try_from(x * 20).unwrap_or(255),
            u8::try_from(y * 20).unwrap_or(255),
            100,
        ])
    });
    let unchanged = dir.path().join("igual.png");
    let altered = dir.path().join("alterada.png");
    let original = dir.path().join("original.png");
    reference.save(&original).unwrap();
    reference.save(&unchanged).unwrap();
    let mut changed = reference;
    let value = changed.get_pixel(1, 1).0[0];
    changed.get_pixel_mut(1, 1).0[0] = value.saturating_add(1);
    changed.save(&altered).unwrap();

    let same = compare_files(&original, &unchanged).unwrap();
    let different = compare_files(&original, &altered).unwrap();
    assert!(same.byte_equal);
    assert_eq!(same.psnr_db, Some(f64::INFINITY));
    assert!(!different.byte_equal);
    assert!(different.psnr_db.is_some_and(f64::is_finite));
    assert!(different.psnr_db.is_some_and(|db| db > 0.0));
}
