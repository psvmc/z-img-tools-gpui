use super::png_opt::optimize_png_bytes;
use super::types::{ImageOpError, extension_lower};
use image::codecs::bmp::BmpEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType as PngFilterType, PngEncoder};
use image::imageops::FilterType;
use image::{ColorType, DynamicImage, ExtendedColorType, GenericImageView, ImageEncoder};
use std::fs;
use std::path::Path;

/// 有损格式重编码质量序列：优先高质量，若结果仍不小于原文件则逐级降低。
const LOSSY_QUALITIES: [u8; 7] = [90, 80, 70, 60, 50, 40, 30];
/// 尺寸压缩后的 PNG 再做一次无损优化，避免比原图更大。
const PNG_OPT_LEVEL: u8 = 3;

fn compute_resize_dims(
    src_w: u32,
    src_h: u32,
    target_w: u32,
    target_h: u32,
) -> Result<(u32, u32), ImageOpError> {
    if target_w == 0 && target_h == 0 {
        return Err(ImageOpError::Unsupported(
            "缩放时目标宽高不能同时为 0".to_string(),
        ));
    }
    if src_w == 0 || src_h == 0 {
        return Err(ImageOpError::Unsupported("无效图片尺寸".to_string()));
    }

    let (dst_w, dst_h) = if target_w == 0 {
        let h = src_h.min(target_h);
        let scale = h as f64 / src_h as f64;
        let w = ((src_w as f64) * scale).round().max(1.0) as u32;
        (w, h)
    } else if target_h == 0 {
        let w = src_w.min(target_w);
        let scale = w as f64 / src_w as f64;
        let h = ((src_h as f64) * scale).round().max(1.0) as u32;
        (w, h)
    } else {
        let scale_w = target_w as f64 / src_w as f64;
        let scale_h = target_h as f64 / src_h as f64;
        let scale = scale_w.min(scale_h).min(1.0);
        let w = ((src_w as f64) * scale).round().max(1.0) as u32;
        let h = ((src_h as f64) * scale).round().max(1.0) as u32;
        (w, h)
    };

    if dst_w > src_w || dst_h > src_h {
        Ok((src_w, src_h))
    } else {
        Ok((dst_w, dst_h))
    }
}

/// 按原图色彩类型编码 PNG（灰度 / 灰度+透明 / RGB / RGBA），避免无谓扩成 RGBA 四通道。
fn encode_png(img: &DynamicImage) -> Result<Vec<u8>, ImageOpError> {
    let mut buf = Vec::new();
    let enc = PngEncoder::new_with_quality(&mut buf, CompressionType::Best, PngFilterType::Adaptive);
    match img.color() {
        ColorType::L8 => {
            let data = img.to_luma8();
            enc.write_image(
                data.as_raw(),
                data.width(),
                data.height(),
                ExtendedColorType::L8,
            )?;
        }
        ColorType::La8 => {
            let data = img.to_luma_alpha8();
            enc.write_image(
                data.as_raw(),
                data.width(),
                data.height(),
                ExtendedColorType::La8,
            )?;
        }
        ColorType::Rgb8 => {
            let data = img.to_rgb8();
            enc.write_image(
                data.as_raw(),
                data.width(),
                data.height(),
                ExtendedColorType::Rgb8,
            )?;
        }
        _ => {
            let data = img.to_rgba8();
            enc.write_image(
                data.as_raw(),
                data.width(),
                data.height(),
                ExtendedColorType::Rgba8,
            )?;
        }
    }
    Ok(buf)
}

fn encode_jpeg_within_budget(img: &DynamicImage, original: u64) -> Result<Vec<u8>, ImageOpError> {
    let rgb = img.to_rgb8();
    let mut best = Vec::new();
    for q in LOSSY_QUALITIES {
        let mut buf = Vec::new();
        JpegEncoder::new_with_quality(&mut buf, q).write_image(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            ExtendedColorType::Rgb8,
        )?;
        let fits = (buf.len() as u64) <= original;
        best = buf;
        if fits {
            break;
        }
    }
    Ok(best)
}

fn encode_webp_within_budget(img: &DynamicImage, original: u64) -> Result<Vec<u8>, ImageOpError> {
    let rgba = img.to_rgba8();
    let enc = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());
    let mut best = Vec::new();
    for q in LOSSY_QUALITIES {
        let mem = enc.encode(q as f32);
        best = mem.to_vec();
        if (best.len() as u64) <= original {
            break;
        }
    }
    Ok(best)
}

pub fn resize_image_only_shrink(
    input: &Path,
    output: &Path,
    target_w: u32,
    target_h: u32,
    strip_metadata: bool,
) -> Result<(u64, u64), ImageOpError> {
    let original = fs::metadata(input)?.len();
    let img = image::open(input)?;
    let (src_w, src_h) = img.dimensions();
    let (dst_w, dst_h) = compute_resize_dims(src_w, src_h, target_w, target_h)?;

    // 尺寸没有变化时不做重编码，直接返回原文件，避免无损/高分重编码反而变大。
    if dst_w == src_w && dst_h == src_h {
        if input == output {
            return Ok((original, original));
        }
        if let Some(parent) = output.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(input, output)?;
        let out_len = fs::metadata(output)?.len();
        return Ok((original, out_len));
    }

    let resized = img.resize_exact(dst_w, dst_h, FilterType::Lanczos3);
    let ext = extension_lower(input).unwrap_or_default();
    let buf = match ext.as_str() {
        "png" => {
            let encoded = encode_png(&resized)?;
            let optimized = optimize_png_bytes(&encoded, PNG_OPT_LEVEL, strip_metadata)
                .ok()
                .filter(|data| data.len() <= encoded.len());
            optimized.unwrap_or(encoded)
        }
        "jpg" | "jpeg" => encode_jpeg_within_budget(&resized, original)?,
        "webp" => encode_webp_within_budget(&resized, original)?,
        "bmp" => {
            let rgb = resized.to_rgb8();
            let mut buf = Vec::new();
            let enc = BmpEncoder::new(&mut buf);
            enc.write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )?;
            buf
        }
        _ => {
            return Err(ImageOpError::Unsupported(
                "缩放目前支持 PNG / JPG / WebP / BMP".to_string(),
            ));
        }
    };

    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output, &buf)?;
    Ok((original, buf.len() as u64))
}

#[cfg(test)]
mod tests {
    use super::resize_image_only_shrink;
    use image::{ColorType, GrayImage, Luma, Rgb, RgbImage};

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "z-img-tools-resize-test-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn same_size_and_same_path_is_untouched() {
        let dir = temp_dir("noop");
        let path = dir.join("same.png");
        RgbImage::from_pixel(32, 32, Rgb([10, 20, 30]))
            .save(&path)
            .unwrap();
        let before = std::fs::read(&path).unwrap();

        let (original, output) = resize_image_only_shrink(&path, &path, 32, 32, false).unwrap();

        assert_eq!(original, before.len() as u64);
        assert_eq!(output, original);
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn same_size_copies_original_even_when_stripping_metadata() {
        let dir = temp_dir("copy");
        let input = dir.join("in.png");
        let output = dir.join("out.png");
        RgbImage::from_pixel(64, 64, Rgb([90, 120, 200]))
            .save(&input)
            .unwrap();
        let before = std::fs::read(&input).unwrap();

        let (original, out_len) = resize_image_only_shrink(&input, &output, 64, 0, true).unwrap();

        assert_eq!(original, before.len() as u64);
        assert_eq!(out_len, original);
        assert_eq!(std::fs::read(&output).unwrap(), before);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn keeps_aspect_ratio_when_only_width_given() {
        let dir = temp_dir("ratio");
        let input = dir.join("in.png");
        let output = dir.join("out.png");
        RgbImage::from_pixel(100, 50, Rgb([1, 2, 3]))
            .save(&input)
            .unwrap();

        resize_image_only_shrink(&input, &output, 40, 0, false).unwrap();

        let resized = image::open(&output).unwrap();
        assert_eq!((resized.width(), resized.height()), (40, 20));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn png_resize_preserves_grayscale_color_type() {
        let dir = temp_dir("gray");
        let input = dir.join("in.png");
        let output = dir.join("out.png");
        let mut gray = GrayImage::new(120, 80);
        for (x, y, px) in gray.enumerate_pixels_mut() {
            *px = Luma([((x * 2 + y) % 256) as u8]);
        }
        gray.save(&input).unwrap();

        resize_image_only_shrink(&input, &output, 60, 0, false).unwrap();

        let resized = image::open(&output).unwrap();
        assert_eq!((resized.width(), resized.height()), (60, 40));
        assert_eq!(resized.color(), ColorType::L8);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
