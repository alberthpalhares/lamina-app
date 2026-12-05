use std::path::Path;

use image::DynamicImage;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Comparison {
    pub byte_equal: bool,
    pub dimensions: Option<(u32, u32)>,
    pub psnr_db: Option<f64>,
    pub note: Option<String>,
}

/// Compara bytes mesmo quando a imagem decodificada é visualmente igual.
pub(super) fn compare_files(first: &Path, second: &Path) -> Result<Comparison, String> {
    let first_bytes = std::fs::read(first).map_err(|e| format!("{}: {e}", first.display()))?;
    let second_bytes = std::fs::read(second).map_err(|e| format!("{}: {e}", second.display()))?;
    let byte_equal = first_bytes == second_bytes;
    if is_pdf(first) && is_pdf(second) {
        return Ok(Comparison {
            byte_equal,
            dimensions: None,
            psnr_db: None,
            note: Some(
                "PSNR não se aplica ao PDF; compare JPEG/TIFF junto desta igualdade.".into(),
            ),
        });
    }
    let first_image = image::load_from_memory(&first_bytes)
        .map_err(|e| format!("{}: imagem inválida: {e}", first.display()))?;
    let second_image = image::load_from_memory(&second_bytes)
        .map_err(|e| format!("{}: imagem inválida: {e}", second.display()))?;
    Ok(compare_images(byte_equal, first_image, second_image))
}

fn is_pdf(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case("pdf"))
}

fn compare_images(byte_equal: bool, first: DynamicImage, second: DynamicImage) -> Comparison {
    let first = first.to_rgb8();
    let second = second.to_rgb8();
    let dimensions = first.dimensions();
    if dimensions != second.dimensions() {
        return Comparison {
            byte_equal,
            dimensions: Some(dimensions),
            psnr_db: None,
            note: Some(format!(
                "dimensões diferentes: {}×{} e {}×{}",
                dimensions.0,
                dimensions.1,
                second.width(),
                second.height()
            )),
        };
    }
    let squared_error: f64 = first
        .as_raw()
        .iter()
        .zip(second.as_raw())
        .map(|(a, b)| f64::from(a.abs_diff(*b)).powi(2))
        .sum();
    let mse = squared_error / f64::from(first.width()) / f64::from(first.height()) / 3.0;
    let psnr_db = if mse == 0.0 {
        f64::INFINITY
    } else {
        10.0 * ((255.0_f64 * 255.0) / mse).log10()
    };
    Comparison {
        byte_equal,
        dimensions: Some(dimensions),
        psnr_db: Some(psnr_db),
        note: None,
    }
}

pub(super) fn print_comparison(comparison: &Comparison) {
    println!(
        "igualdade byte a byte: {}",
        if comparison.byte_equal { "sim" } else { "não" }
    );
    if let Some((width, height)) = comparison.dimensions {
        println!("dimensões: {width}×{height}");
    }
    if let Some(psnr) = comparison.psnr_db {
        if psnr.is_infinite() {
            println!("PSNR: infinito dB (pixels idênticos)");
        } else {
            println!("PSNR: {psnr:.2} dB");
        }
    }
    if let Some(note) = &comparison.note {
        println!("observação: {note}");
    }
}
