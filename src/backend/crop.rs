//! 按原图坐标矩形裁剪图片。

use super::types::ImageOpError;
use std::path::Path;

/// `x/y/width/height` 均为原图像素坐标。
pub fn crop_image(
    input: &Path,
    output: &Path,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> Result<(u64, u64), ImageOpError> {
    let original = std::fs::metadata(input)?.len();
    if width == 0 || height == 0 {
        return Err(ImageOpError::Unsupported("裁剪区域不能为空".to_string()));
    }
    let img = image::open(input)?;
    use image::GenericImageView;
    let (src_w, src_h) = img.dimensions();
    let x = x.min(src_w.saturating_sub(1));
    let y = y.min(src_h.saturating_sub(1));
    let width = width.min(src_w - x);
    let height = height.min(src_h - y);

    let cropped = img.crop_imm(x, y, width, height);
    let ext = super::types::extension_lower(input).unwrap_or_else(|| "png".to_string());
    let mut buf = Vec::new();
    match ext.as_str() {
        "png" => {
            use image::codecs::png::PngEncoder;
            use image::{ExtendedColorType, ImageEncoder};
            let rgba = cropped.to_rgba8();
            PngEncoder::new(&mut buf).write_image(
                rgba.as_raw(), rgba.width(), rgba.height(), ExtendedColorType::Rgba8,
            )?;
        }
        "jpg" | "jpeg" => {
            use image::codecs::jpeg::JpegEncoder;
            use image::{ExtendedColorType, ImageEncoder};
            let rgb = cropped.to_rgb8();
            JpegEncoder::new_with_quality(&mut buf, 90).write_image(
                rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8,
            )?;
        }
        "webp" => {
            let rgba = cropped.to_rgba8();
            buf = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height())
                .encode(90.0)
                .to_vec();
        }
        "bmp" => {
            use image::codecs::bmp::BmpEncoder;
            use image::{ExtendedColorType, ImageEncoder};
            let rgb = cropped.to_rgb8();
            BmpEncoder::new(&mut buf).write_image(
                rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8,
            )?;
        }
        _ => {
            return Err(ImageOpError::Unsupported(
                "裁剪目前支持 PNG / JPG / WebP / BMP".to_string(),
            ));
        }
    }
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(output, &buf)?;
    Ok((original, buf.len() as u64))
}

#[cfg(test)]
mod tests {
    use super::crop_image;
    use image::{GenericImageView, Rgb, RgbImage};

    #[test]
    fn crops_to_requested_rect() {
        let dir = std::env::temp_dir().join(format!("z-img-tools-crop-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("in.png");
        let output = dir.join("out.png");
        RgbImage::from_pixel(64, 48, Rgb([10, 20, 30])).save(&input).unwrap();

        let (original, result) = crop_image(&input, &output, 4, 8, 20, 16).unwrap();
        assert!(original > 0 && result > 0);
        let image = image::open(&output).unwrap();
        assert_eq!(image.dimensions(), (20, 16));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
