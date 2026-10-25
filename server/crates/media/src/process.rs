use std::io::Cursor;

use fast_image_resize::{IntoImageView, Resizer, images::Image};
use image::{DynamicImage, ImageDecoder, ImageReader, Limits};
use rgb::FromSlice;
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Longest edge in pixels for each variant. Images are never upscaled.
pub const VARIANTS: [(&str, u32); 3] = [("thumb", 320), ("card", 720), ("full", 1600)];
/// Refuse decoding anything larger (decompression bombs).
pub const MAX_PIXELS: u64 = 40_000_000;

const AVIF_QUALITY: f32 = 55.0;
const AVIF_SPEED: u8 = 8;
const WEBP_QUALITY: f32 = 75.0;

#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
    #[error("unsupported image format")]
    UnsupportedFormat,
    #[error("image is too large")]
    TooLarge,
    #[error("could not decode image: {0}")]
    Decode(String),
    #[error("could not encode image: {0}")]
    Encode(String),
}

#[derive(Debug, Clone, Serialize)]
pub struct Variant {
    pub name: &'static str,
    pub width: u32,
    pub height: u32,
    pub avif: Vec<u8>,
    pub webp: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Processed {
    /// Hex SHA-256 of the uploaded bytes; storage keys derive from it.
    pub sha256: String,
    pub width: u32,
    pub height: u32,
    pub blurhash: String,
    pub variants: Vec<Variant>,
}

impl Processed {
    pub fn total_bytes(&self) -> usize {
        self.variants
            .iter()
            .map(|v| v.avif.len() + v.webp.len())
            .sum()
    }

    /// `img/ab/abcdef…`: the directory holding this image's variant files.
    pub fn key_prefix(&self) -> String {
        format!("img/{}/{}", &self.sha256[..2], self.sha256)
    }
}

fn sniff(bytes: &[u8]) -> Option<image::ImageFormat> {
    match bytes {
        [0xFF, 0xD8, 0xFF, ..] => Some(image::ImageFormat::Jpeg),
        [0x89, b'P', b'N', b'G', ..] => Some(image::ImageFormat::Png),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some(image::ImageFormat::WebP),
        _ => None,
    }
}

fn decode(bytes: &[u8]) -> Result<DynamicImage, ProcessError> {
    let format = sniff(bytes).ok_or(ProcessError::UnsupportedFormat)?;
    let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_PIXELS * 4);
    reader.limits(limits);
    let mut decoder = reader
        .into_decoder()
        .map_err(|e| ProcessError::Decode(e.to_string()))?;
    let (w, h) = decoder.dimensions();
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(ProcessError::TooLarge);
    }
    let orientation = decoder
        .orientation()
        .map_err(|e| ProcessError::Decode(e.to_string()))?;
    let mut img = DynamicImage::from_decoder(decoder).map_err(|e| match e {
        image::ImageError::Limits(_) => ProcessError::TooLarge,
        e => ProcessError::Decode(e.to_string()),
    })?;
    img.apply_orientation(orientation);
    Ok(img)
}

fn fit(w: u32, h: u32, max: u32) -> (u32, u32) {
    if w.max(h) <= max {
        return (w, h);
    }
    if w >= h {
        (
            max,
            ((u64::from(h) * u64::from(max)) / u64::from(w)).max(1) as u32,
        )
    } else {
        (
            ((u64::from(w) * u64::from(max)) / u64::from(h)).max(1) as u32,
            max,
        )
    }
}

fn resize(src: &DynamicImage, w: u32, h: u32) -> Result<Image<'static>, ProcessError> {
    let mut dst = Image::new(
        w,
        h,
        src.pixel_type()
            .ok_or_else(|| ProcessError::Encode("pixel type".into()))?,
    );
    Resizer::new()
        .resize(src, &mut dst, None)
        .map_err(|e| ProcessError::Encode(e.to_string()))?;
    Ok(dst)
}

fn encode_avif(rgba: &[u8], w: u32, h: u32) -> Result<Vec<u8>, ProcessError> {
    let img = ravif::Img::new(rgba.as_rgba(), w as usize, h as usize);
    ravif::Encoder::new()
        .with_quality(AVIF_QUALITY)
        .with_speed(AVIF_SPEED)
        .with_alpha_quality(AVIF_QUALITY)
        .encode_rgba(img)
        .map(|r| r.avif_file)
        .map_err(|e| ProcessError::Encode(e.to_string()))
}

fn encode_webp(rgba: &[u8], w: u32, h: u32) -> Vec<u8> {
    webp::Encoder::from_rgba(rgba, w, h)
        .encode(WEBP_QUALITY)
        .to_vec()
}

/// Decodes, orients and re-encodes an uploaded image. CPU-heavy: call from
/// a blocking thread.
pub fn process(bytes: &[u8]) -> Result<Processed, ProcessError> {
    let img = decode(bytes)?.into_rgba8().into();
    let img: DynamicImage = img;
    let (w, h) = (img.width(), img.height());

    let mut variants = Vec::with_capacity(VARIANTS.len());
    let mut last_size = None;
    for (name, max) in VARIANTS {
        let (vw, vh) = fit(w, h, max);
        // Small originals would yield identical larger variants; reuse the previous one.
        if last_size == Some((vw, vh))
            && let Some(prev) = variants.last()
        {
            let prev: &Variant = prev;
            variants.push(Variant {
                name,
                ..prev.clone()
            });
            continue;
        }
        let resized = resize(&img, vw, vh)?;
        let rgba = resized.buffer();
        variants.push(Variant {
            name,
            width: vw,
            height: vh,
            avif: encode_avif(rgba, vw, vh)?,
            webp: encode_webp(rgba, vw, vh),
        });
        last_size = Some((vw, vh));
    }

    // BlurHash from a tiny copy: fast, and plenty for a placeholder.
    let (bw, bh) = fit(w, h, 32);
    let tiny = resize(&img, bw, bh)?;
    let blurhash = blurhash::encode(4, 3, bw, bh, tiny.buffer())
        .map_err(|e| ProcessError::Encode(e.to_string()))?;

    Ok(Processed {
        sha256: hex::encode(Sha256::digest(bytes)),
        width: w,
        height: h,
        blurhash,
        variants,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb};

    fn jpeg(w: u32, h: u32) -> Vec<u8> {
        let img = ImageBuffer::from_fn(w, h, |x, y| Rgb([(x % 256) as u8, (y % 256) as u8, 120]));
        let mut out = Vec::new();
        DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Jpeg)
            .unwrap();
        out
    }

    #[test]
    fn fit_keeps_aspect_and_never_upscales() {
        assert_eq!(fit(4000, 3000, 1600), (1600, 1200));
        assert_eq!(fit(3000, 4000, 720), (540, 720));
        assert_eq!(fit(200, 100, 320), (200, 100));
    }

    #[test]
    fn makes_three_variants_in_two_formats() {
        let p = process(&jpeg(2000, 1000)).unwrap();
        assert_eq!((p.width, p.height), (2000, 1000));
        let sizes: Vec<_> = p
            .variants
            .iter()
            .map(|v| (v.name, v.width, v.height))
            .collect();
        assert_eq!(
            sizes,
            [("thumb", 320, 160), ("card", 720, 360), ("full", 1600, 800)]
        );
        for v in &p.variants {
            assert_eq!(&v.avif[4..8], b"ftyp", "{} is AVIF", v.name);
            assert_eq!(&v.webp[8..12], b"WEBP", "{} is WebP", v.name);
        }
        assert_eq!(p.blurhash.len(), 4 + 2 * 4 * 3); // 4x3 components
        assert_eq!(p.key_prefix().len(), "img/xx/".len() + 64);
    }

    #[test]
    fn small_images_reuse_variants() {
        let p = process(&jpeg(300, 200)).unwrap();
        assert!(p.variants.iter().all(|v| (v.width, v.height) == (300, 200)));
    }

    #[test]
    fn rejects_non_images_and_bombs() {
        assert!(matches!(
            process(b"not an image at all"),
            Err(ProcessError::UnsupportedFormat)
        ));
        assert!(matches!(
            process(b"\x00\x00\x00\x18ftypheic"),
            Err(ProcessError::UnsupportedFormat)
        ));
        // A PNG header claiming 50000x50000 pixels.
        let mut png = Vec::new();
        png.extend_from_slice(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR");
        png.extend_from_slice(&50_000u32.to_be_bytes());
        png.extend_from_slice(&50_000u32.to_be_bytes());
        png.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
        assert!(matches!(
            process(&png),
            Err(ProcessError::TooLarge | ProcessError::Decode(_))
        ));
    }
}
