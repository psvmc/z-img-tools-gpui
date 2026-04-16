use super::types::ImageOpError;
use std::fs;
use std::path::Path;

pub fn encode_webp(
    input: &Path,
    output: &Path,
    quality: u8,
    lossless: bool,
) -> Result<(u64, u64), ImageOpError> {
    let original = fs::metadata(input)?.len();
    let img = image::open(input)?;
    let rgba = img.to_rgba8();
    let enc = webp::Encoder::from_rgba(rgba.as_raw(), rgba.width(), rgba.height());
    let mem = if lossless {
        enc.encode_lossless()
    } else {
        let q = quality.clamp(1, 100) as f32;
        enc.encode(q)
    };
    let buf: Vec<u8> = mem.to_vec();
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output, &buf)?;
    Ok((original, buf.len() as u64))
}
