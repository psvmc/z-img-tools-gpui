//! 通用格式互转：解码任意受支持图片，按目标格式重新编码。

use super::types::{ConvertFormat, ImageOpError};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder};
use std::fs;
use std::path::Path;

pub fn convert_image(
    input: &Path,
    output: &Path,
    target: ConvertFormat,
    quality: u8,
    lossless: bool,
) -> Result<(u64, u64), ImageOpError> {
    let original = fs::metadata(input)?.len();
    let img = image::open(input)?;
    let mut buf = Vec::new();
    match target {
        ConvertFormat::Png => {
            let rgba = img.to_rgba8();
            PngEncoder::new(&mut buf).write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                ExtendedColorType::Rgba8,
            )?;
        }
        ConvertFormat::Jpeg => {
            let rgb = img.to_rgb8();
            JpegEncoder::new_with_quality(&mut buf, quality.clamp(1, 100)).write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )?;
        }
        ConvertFormat::Webp => {
            let rgba = img.to_rgba8();
            let enc = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());
            let mem = if lossless {
                enc.encode_lossless()
            } else {
                enc.encode(quality.clamp(1, 100) as f32)
            };
            buf = mem.to_vec();
        }
    }
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output, &buf)?;
    Ok((original, buf.len() as u64))
}

#[cfg(test)]
mod tests {
    use super::convert_image;
    use crate::backend::ConvertFormat;
    use image::{GenericImageView, Rgb, RgbImage};

    #[test]
    fn converts_png_to_jpeg_and_webp() {
        let dir = std::env::temp_dir().join(format!(
            "z-img-tools-convert-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("in.png");
        RgbImage::from_pixel(24, 24, Rgb([40, 120, 200]))
            .save(&input)
            .unwrap();

        for (target, ext) in [
            (ConvertFormat::Jpeg, "jpg"),
            (ConvertFormat::Webp, "webp"),
            (ConvertFormat::Png, "png"),
        ] {
            let out = dir.join(format!("out.{ext}"));
            let (original, output) = convert_image(&input, &out, target, 90, false).unwrap();
            assert!(original > 0);
            assert!(output > 0);
            let decoded = image::open(&out).unwrap();
            assert_eq!(decoded.dimensions(), (24, 24));
        }

        let lossless = dir.join("lossless.webp");
        let (_, output) = convert_image(&input, &lossless, ConvertFormat::Webp, 10, true).unwrap();
        assert!(output > 0);
        let decoded = image::open(&lossless).unwrap();
        let pixel = decoded.get_pixel(0, 0);
        assert_eq!((pixel[0], pixel[1], pixel[2]), (40, 120, 200));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
