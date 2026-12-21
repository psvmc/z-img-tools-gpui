use super::types::{ImageOpError, is_png};
use oxipng::{Deflater, Options, StripChunks, optimize_from_memory};
use std::fs;
use std::path::Path;
use std::time::Duration;

pub(super) fn oxipng_options(level: u8, strip_metadata: bool) -> Options {
    let level = level.clamp(1, 6);
    let mut o = Options::default();
    o.optimize_alpha = true;
    if strip_metadata {
        o.strip = StripChunks::All;
    }

    let (compression, fast_eval, timeout_secs) = match level {
        1 => (1, true, 10),
        2 => (3, true, 15),
        3 => (5, true, 15),
        4 => (7, false, 20),
        5 => (9, false, 20),
        _ => (12, false, 30),
    };

    o.fast_evaluation = fast_eval;
    o.deflater = Deflater::Libdeflater { compression };
    o.timeout = Some(Duration::from_secs(timeout_secs));
    o
}

pub(super) fn optimize_png_bytes(
    data: &[u8],
    level: u8,
    strip_metadata: bool,
) -> Result<Vec<u8>, ImageOpError> {
    optimize_from_memory(data, &oxipng_options(level, strip_metadata))
        .map_err(|e| ImageOpError::Oxipng(e.to_string()))
}

pub fn compress_png_lossless(
    input: &Path,
    output: &Path,
    level: u8,
    strip_metadata: bool,
) -> Result<(u64, u64), ImageOpError> {
    if !is_png(input) {
        return Err(ImageOpError::Unsupported("仅支持 PNG 无损压缩".to_string()));
    }
    let data = fs::read(input)?;
    let original = data.len() as u64;
    let optimized = optimize_png_bytes(&data, level, strip_metadata)?;
    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(output, &optimized)?;
    Ok((original, optimized.len() as u64))
}
