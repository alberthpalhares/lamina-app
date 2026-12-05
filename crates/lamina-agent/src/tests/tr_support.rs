use std::path::PathBuf;

use lamina_core::CaptureTime;
use lamina_media::{CatalogEntry, ImportReport};

/// Um catálogo de fotos de 3000 × 2000, uma por minuto a partir das 10h.
pub fn report(count: usize) -> ImportReport {
    let entries = (0..count)
        .map(|i| CatalogEntry {
            path: PathBuf::from(format!("/fotos/p{i:04}.jpg")),
            fingerprint: format!("fp-{i}"),
            file_size: 1,
            modified: 0,
            width: 3000,
            height: 2000,
            exif_orientation: 1,
            taken_at: CaptureTime::from_exif(&format!(
                "2026:09:12 {:02}:{:02}:00",
                10 + i / 60,
                i % 60
            )),
            camera: None,
            thumbnail: PathBuf::new(),
        })
        .collect();
    ImportReport {
        entries,
        ..ImportReport::default()
    }
}
