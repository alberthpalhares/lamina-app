//! TIFF de impressão sem perda (spec CT, regra 5): RGB de 8 bits, compressão Deflate, perfil de
//! cor no espaço da saída e resolução em pontos por polegada.

use std::borrow::Cow;
use std::io::Cursor;

use image::RgbaImage;
use tiff::encoder::colortype::RGB8;
use tiff::encoder::{Compression, DeflateLevel, Rational, TiffEncoder, TiffValue};
use tiff::tags::{ResolutionUnit, Tag, Type};

const COMPRESSION_LEVEL: DeflateLevel = DeflateLevel::Fast;

/// O perfil ICC vai no tipo UNDEFINED, como pede a nota técnica do ICC sobre TIFF.
struct Undefined<'a>(&'a [u8]);

impl TiffValue for Undefined<'_> {
    const BYTE_LEN: u8 = 1;
    const FIELD_TYPE: Type = Type::UNDEFINED;

    fn count(&self) -> usize {
        self.0.len()
    }

    fn data(&self) -> Cow<'_, [u8]> {
        Cow::Borrowed(self.0)
    }
}

/// Codifica a imagem em TIFF com o perfil `profile` e densidade `dpi`.
pub fn encode(image: RgbaImage, dpi: u32, profile: &[u8]) -> Result<Vec<u8>, String> {
    encode_with_level(image, dpi, profile, COMPRESSION_LEVEL)
}

fn encode_with_level(
    image: RgbaImage,
    dpi: u32,
    profile: &[u8],
    level: DeflateLevel,
) -> Result<Vec<u8>, String> {
    let (width, height) = image.dimensions();
    let rgb = crate::jpeg::drop_alpha(image);
    let mut out = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut out)
        .map_err(|e| e.to_string())?
        .with_compression(Compression::Deflate(level));
    let mut tiff = encoder
        .new_image::<RGB8>(width, height)
        .map_err(|e| e.to_string())?;
    tiff.encoder()
        .write_tag(Tag::IccProfile, Undefined(profile))
        .map_err(|e| e.to_string())?;
    tiff.resolution(ResolutionUnit::Inch, Rational { n: dpi, d: 1 });
    tiff.write_data(&rgb).map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::Instant;

    use super::*;
    use lamina_core::testing::{HEAVY_TRIES, budget};
    use tiff::decoder::{Decoder, DecodingResult};

    #[test]
    fn p3_b1_tiff_usa_deflate_rapido_sem_perder_pixels() {
        assert_eq!(COMPRESSION_LEVEL, DeflateLevel::Fast);
        let image = RgbaImage::from_fn(48, 32, |x, y| {
            let channel = |value: u32| u8::try_from(value & 0xff).unwrap_or(0);
            image::Rgba([channel(x * 13), channel(y * 29), channel(x ^ y), 255])
        });
        let pixels = crate::jpeg::drop_alpha(image.clone());
        let profile = crate::jpeg::srgb_profile().unwrap();
        let bytes = encode(image, 300, profile).unwrap();
        let mut decoder = Decoder::new(Cursor::new(bytes)).unwrap();
        assert_eq!(decoder.dimensions().unwrap(), (48, 32));
        assert_eq!(decoder.get_tag_u32(Tag::Compression).unwrap(), 8);
        assert_eq!(decoder.get_tag_u8_vec(Tag::IccProfile).unwrap(), profile);
        assert_eq!(decoder.get_tag_u32_vec(Tag::XResolution).unwrap(), [300, 1]);
        let decoded = match decoder.read_image().unwrap() {
            DecodingResult::U8(decoded) => decoded,
            _ => Vec::new(),
        };
        assert_eq!(decoded, pixels);
    }

    #[test]
    #[ignore = "medição manual P3, três pares de codificação TIFF"]
    fn mede_deflate_balanced_e_rapido() {
        const SIZE: u32 = 3_600;
        let image = RgbaImage::from_fn(SIZE, SIZE, |x, y| {
            let n = x
                .wrapping_mul(73)
                .wrapping_add(y.wrapping_mul(151))
                .wrapping_add(x.wrapping_mul(y).wrapping_mul(17));
            let channel = |value: u32| u8::try_from(value & 0xff).unwrap_or(0);
            image::Rgba([channel(n >> 3), channel(n >> 11), channel(n >> 19), 255])
        });
        let profile = crate::jpeg::srgb_profile().unwrap();
        let mut balanced_ms = Vec::with_capacity(HEAVY_TRIES);
        let mut fast_ms = Vec::with_capacity(HEAVY_TRIES);
        let mut balanced_bytes = 0;
        let mut fast_bytes = 0;
        for round in 1..=HEAVY_TRIES {
            for (name, level) in [
                ("balanced", DeflateLevel::Balanced),
                ("fast", DeflateLevel::Fast),
            ] {
                let input = image.clone();
                let started = Instant::now();
                let bytes = encode_with_level(input, 300, profile, level).unwrap();
                let duration = started.elapsed();
                assert!(duration < budget(5_000), "{name} demorou {duration:?}");
                let elapsed = duration.as_millis();
                let mut decoder = Decoder::new(Cursor::new(&bytes)).unwrap();
                assert_eq!(decoder.dimensions().unwrap(), (SIZE, SIZE));
                let pixels = match decoder.read_image().unwrap() {
                    DecodingResult::U8(pixels) => pixels,
                    _ => Vec::new(),
                };
                assert_eq!(pixels, crate::jpeg::drop_alpha(image.clone()));
                if name == "balanced" {
                    balanced_ms.push(elapsed);
                    balanced_bytes = bytes.len();
                } else {
                    fast_ms.push(elapsed);
                    fast_bytes = bytes.len();
                }
                println!(
                    "P3-TIFF round={round} mode={name} ms={elapsed} bytes={}",
                    bytes.len()
                );
            }
        }
        balanced_ms.sort_unstable();
        fast_ms.sort_unstable();
        assert!(
            balanced_ms[1] >= fast_ms[1] * 2,
            "medianas: Balanced={} ms, Fast={} ms",
            balanced_ms[1],
            fast_ms[1]
        );
        assert!(
            u128::try_from(fast_bytes).unwrap() * 100
                <= u128::try_from(balanced_bytes).unwrap() * 101,
            "tamanho: Balanced={balanced_bytes}, Fast={fast_bytes}"
        );
        println!(
            "P3-TIFF median balanced={}ms fast={}ms sizes balanced={} fast={}",
            balanced_ms[1], fast_ms[1], balanced_bytes, fast_bytes
        );
    }
}
