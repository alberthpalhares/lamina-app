//! Lotes ponderados da importação (spec TR, regras 1 e 2).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::derive::{Opened, jpeg_reduced_shape, open, write_derived};
use crate::resources::{ResourceBudget, estimate_photo_memory, would_exceed_budget};
use crate::thumbnail::DerivedDirs;
use crate::{CatalogEntry, ImageFormat, MediaError, map_photos};

use super::ImportReport;

/// Lê cada arquivo uma vez, monta lotes dentro do orçamento e os processa em paralelo.
pub(super) fn process_pending(
    pending: Vec<(PathBuf, i64, i64)>,
    dirs: DerivedDirs<'_>,
    budget: ResourceBudget,
    step: &(dyn Fn() + Sync + Send),
    report: &mut ImportReport,
) -> Vec<CatalogEntry> {
    let mut batch = Vec::new();
    let mut reserved = 0_u64;
    let mut fresh = Vec::new();
    for (path, size, modified) in pending {
        let file_bytes = u64::try_from(size).unwrap_or(u64::MAX);
        if file_bytes > budget.photo_memory_bytes {
            report.failures.push((
                path,
                memory_limit_reason(file_bytes, budget.photo_memory_bytes),
            ));
            step();
            continue;
        }
        if !batch.is_empty() && would_exceed_budget(reserved, file_bytes, budget.photo_memory_bytes)
        {
            append_batch(std::mem::take(&mut batch), dirs, step, report, &mut fresh);
            reserved = 0;
        }
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                report
                    .failures
                    .push((path.clone(), MediaError::io(&path)(error).to_string()));
                step();
                continue;
            }
        };
        let opened = match open(&path, &bytes) {
            Ok(opened) => opened,
            Err(error) => {
                report.failures.push((path, error.to_string()));
                step();
                continue;
            }
        };
        let estimate = estimate(&path, &bytes, &opened);
        if estimate > budget.photo_memory_bytes {
            report.failures.push((
                path,
                memory_limit_reason(estimate, budget.photo_memory_bytes),
            ));
            step();
            continue;
        }
        if !batch.is_empty() && would_exceed_budget(reserved, estimate, budget.photo_memory_bytes) {
            append_batch(std::mem::take(&mut batch), dirs, step, report, &mut fresh);
            reserved = 0;
        }
        reserved = reserved.saturating_add(estimate);
        batch.push(PreparedPhoto {
            path,
            bytes,
            opened,
            stamp: (size, modified),
        });
    }
    if !batch.is_empty() {
        append_batch(batch, dirs, step, report, &mut fresh);
    }
    fresh
}

fn estimate(path: &Path, bytes: &[u8], opened: &Opened) -> u64 {
    let file_bytes = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if ImageFormat::from_path(path) == Some(ImageFormat::Jpeg)
        && let Some((width, height, bytes_per_pixel)) =
            jpeg_reduced_shape(bytes, crate::thumbnail::SCREEN_SIZE)
    {
        return estimate_photo_memory(file_bytes, width, height, 4.max(bytes_per_pixel));
    }
    let bytes_per_pixel = match ImageFormat::from_path(path) {
        Some(ImageFormat::Jpeg) => 4,
        _ => 8,
    };
    estimate_photo_memory(
        file_bytes,
        opened.metadata.width,
        opened.metadata.height,
        bytes_per_pixel,
    )
}

fn memory_limit_reason(estimate: u64, budget: u64) -> String {
    let mebibytes = |bytes: u64| bytes.div_ceil(1024 * 1024);
    format!(
        "estimativa de {} MB supera o limite atual de {} MB de memória para importar",
        mebibytes(estimate),
        mebibytes(budget)
    )
}

fn append_batch(
    batch: Vec<PreparedPhoto>,
    dirs: DerivedDirs<'_>,
    step: &(dyn Fn() + Sync + Send),
    report: &mut ImportReport,
    fresh: &mut Vec<CatalogEntry>,
) {
    let in_flight = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    let results = map_photos(batch, |prepared| {
        let running = in_flight.fetch_add(1, Ordering::Relaxed) + 1;
        peak.fetch_max(running, Ordering::Relaxed);
        let path = prepared.path.clone();
        let result = process_prepared(prepared, dirs).map_err(|error| (path, error.to_string()));
        in_flight.fetch_sub(1, Ordering::Relaxed);
        step();
        result
    });
    report.peak_in_flight = report.peak_in_flight.max(peak.load(Ordering::Relaxed));
    for result in results {
        match result {
            Ok((entry, warning)) => {
                report.warnings.extend(warning);
                fresh.push(entry);
            }
            Err(failure) => report.failures.push(failure),
        }
    }
}

#[derive(Debug)]
struct PreparedPhoto {
    path: PathBuf,
    bytes: Vec<u8>,
    opened: Opened,
    stamp: (i64, i64),
}

/// Trata bytes já carregados, sem uma segunda leitura do disco (TR-B3).
#[cfg(test)]
pub(crate) fn process_bytes(
    path: &Path,
    bytes: Vec<u8>,
    stamp: (i64, i64),
    dirs: DerivedDirs<'_>,
) -> Result<(CatalogEntry, Option<String>), MediaError> {
    let opened = open(path, &bytes)?;
    process_prepared(
        PreparedPhoto {
            path: path.to_path_buf(),
            bytes,
            opened,
            stamp,
        },
        dirs,
    )
}

fn process_prepared(
    prepared: PreparedPhoto,
    dirs: DerivedDirs<'_>,
) -> Result<(CatalogEntry, Option<String>), MediaError> {
    let thumbnail = write_derived(&prepared.path, prepared.bytes, &prepared.opened, dirs)?;
    let Opened {
        fingerprint,
        metadata,
        warning,
        ..
    } = prepared.opened;
    let entry = CatalogEntry {
        path: prepared.path,
        fingerprint,
        file_size: prepared.stamp.0,
        modified: prepared.stamp.1,
        width: metadata.width,
        height: metadata.height,
        exif_orientation: metadata.exif_orientation,
        taken_at: metadata.taken_at,
        camera: metadata.camera,
        thumbnail,
    };
    Ok((entry, warning))
}
