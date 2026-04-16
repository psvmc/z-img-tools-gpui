use super::types::ImageOpError;
use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, ImageEncoder};
use std::fs;
use std::path::Path;

pub fn compress_jpeg(input: &Path, output: &Path, quality: u8) -> Result<(u64, u64), ImageOpError> {
    let q = quality.clamp(1, 100);
    let original = fs::metadata(input)?.len();
    let img = image::open(input)?;
    let rgb = img.to_rgb8();
    let mut buf = Vec::new();
    {
        let enc = JpegEncoder::new_with_quality(&mut buf, q);
        enc.write_image(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            ExtendedColorType::Rgb8,
        )?;
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output, &buf)?;
    Ok((original, buf.len() as u64))
}
