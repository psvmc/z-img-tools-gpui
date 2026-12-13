//! 图片缩放：等比 / 强制拉伸 / 百分比，可选是否允许放大。

use super::types::{ImageOpError, ScaleMode, extension_lower};
use image::codecs::bmp::BmpEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::imageops::FilterType;
use image::{ExtendedColorType, GenericImageView, ImageEncoder};
use std::fs;
use std::path::Path;

fn compute_dims(
    src_w: u32,
    src_h: u32,
    mode: ScaleMode,
    target_w: u32,
    target_h: u32,
    percent: u32,
    upscale: bool,
) -> Result<(u32, u32), ImageOpError> {
    if src_w == 0 || src_h == 0 {
        return Err(ImageOpError::Unsupported("无效图片尺寸".to_string()));
    }
    let (w, h) = match mode {
        ScaleMode::Percent => {
            let p = (percent.max(1).min(1000) as f64) / 100.0;
            (
                ((src_w as f64) * p).round().max(1.0) as u32,
                ((src_h as f64) * p).round().max(1.0) as u32,
            )
        }
        ScaleMode::Stretch => {
            if target_w == 0 || target_h == 0 {
                return Err(ImageOpError::Unsupported("拉伸模式需要填写宽和高".to_string()));
            }
            (target_w, target_h)
        }
        ScaleMode::Fit => {
            if target_w == 0 && target_h == 0 {
                return Err(ImageOpError::Unsupported("请填写宽度或高度".to_string()));
            }
            if target_w == 0 {
                let scale = (target_h as f64) / (src_h as f64);
                (
                    ((src_w as f64) * scale).round().max(1.0) as u32,
                    target_h,
                )
            } else if target_h == 0 {
                let scale = (target_w as f64) / (src_w as f64);
                (
                    target_w,
                    ((src_h as f64) * scale).round().max(1.0) as u32,
                )
            } else {
                // 两者都填时按等比适配到框内
                let scale = (target_w as f64 / src_w as f64)
                    .min(target_h as f64 / src_h as f64);
                (
                    ((src_w as f64) * scale).round().max(1.0) as u32,
                    ((src_h as f64) * scale).round().max(1.0) as u32,
                )
            }
        }
    };
    if upscale || mode == ScaleMode::Stretch {
        Ok((w.max(1), h.max(1)))
    } else {
        Ok((w.min(src_w).max(1), h.min(src_h).max(1)))
    }
}

pub fn scale_image(
    input: &Path,
    output: &Path,
    mode: ScaleMode,
    width: u32,
    height: u32,
    percent: u32,
    upscale: bool,
) -> Result<(u64, u64), ImageOpError> {
    let original = fs::metadata(input)?.len();
    let img = image::open(input)?;
    let (src_w, src_h) = img.dimensions();
    let (dst_w, dst_h) = compute_dims(src_w, src_h, mode, width, height, percent, upscale)?;

    if dst_w == src_w && dst_h == src_h && input == output {
        return Ok((original, original));
    }

    let scaled = if (dst_w, dst_h) == (src_w, src_h) {
        img
    } else {
        img.resize_exact(dst_w, dst_h, FilterType::Lanczos3)
    };

    let ext = extension_lower(input).unwrap_or_default();
    let mut buf = Vec::new();
    match ext.as_str() {
        "png" => {
            let rgba = scaled.to_rgba8();
            PngEncoder::new(&mut buf).write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                ExtendedColorType::Rgba8,
            )?;
        }
        "jpg" | "jpeg" => {
            let rgb = scaled.to_rgb8();
            JpegEncoder::new_with_quality(&mut buf, 90).write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )?;
        }
        "webp" => {
            let rgba = scaled.to_rgba8();
            buf = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height())
                .encode(90.0)
                .to_vec();
        }
        "bmp" => {
            let rgb = scaled.to_rgb8();
            BmpEncoder::new(&mut buf).write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )?;
        }
        _ => {
            return Err(ImageOpError::Unsupported(
                "缩放目前支持 PNG / JPG / WebP / BMP".to_string(),
            ));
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
    use super::compute_dims;
    use crate::backend::ScaleMode;

    #[test]
    fn percent_can_upscale_when_allowed() {
        let dims = compute_dims(100, 50, ScaleMode::Percent, 0, 0, 200, true).unwrap();
        assert_eq!(dims, (200, 100));
        let limited = compute_dims(100, 50, ScaleMode::Percent, 0, 0, 200, false).unwrap();
        assert_eq!(limited, (100, 50));
    }

    #[test]
    fn fit_keeps_aspect_ratio() {
        let dims = compute_dims(100, 50, ScaleMode::Fit, 40, 0, 100, false).unwrap();
        assert_eq!(dims, (40, 20));
    }
}
