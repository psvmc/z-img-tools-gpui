use super::types::{ImageOpError, extension_lower};
use image::codecs::bmp::BmpEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::imageops::FilterType;
use image::{ExtendedColorType, GenericImageView, ImageEncoder};
use std::fs;
use std::path::Path;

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

    if dst_w == src_w && dst_h == src_h && !strip_metadata {
        // 输出与源文件相同（无输出目录且未重命名）时无需复制，直接按原样返回。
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
    let mut buf = Vec::new();

    match ext.as_str() {
        "png" => {
            let rgba = resized.to_rgba8();
            let enc = PngEncoder::new(&mut buf);
            enc.write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                ExtendedColorType::Rgba8,
            )?;
        }
        "jpg" | "jpeg" => {
            let rgb = resized.to_rgb8();
            let enc = JpegEncoder::new_with_quality(&mut buf, 90);
            enc.write_image(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                ExtendedColorType::Rgb8,
            )?;
        }
        "webp" => {
            let rgba = resized.to_rgba8();
            let enc = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());
            buf = enc.encode(90.0).to_vec();
        }
        "bmp" => {
            let rgb = resized.to_rgb8();
            let enc = BmpEncoder::new(&mut buf);
            enc.write_image(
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
    use super::resize_image_only_shrink;
    use image::{Rgb, RgbImage};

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
}
