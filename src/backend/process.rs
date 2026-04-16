use super::jpeg::compress_jpeg;
use super::png_opt::compress_png_lossless;
use super::resize::resize_image_only_shrink;
use super::types::{
    cancel_reset, dest_path, extension_lower, is_cancelled, BatchRequest, CompressMode,
    FileProcessResult, ImageOpError,
};
use super::webp::encode_webp;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ProgressEvent {
    pub index: usize,
    pub total: usize,
    pub path: String,
    pub result: Option<FileProcessResult>,
}

pub fn process_batch(
    req: BatchRequest,
    mut progress_cb: impl FnMut(ProgressEvent),
) -> Vec<FileProcessResult> {
    cancel_reset();

    let out_dir = req
        .output_dir
        .as_deref()
        .map(Path::new)
        .filter(|p| !p.as_os_str().is_empty());

    let tag = if req.rename {
        match &req.mode {
            CompressMode::PngLossless { .. } => "_pngopt",
            CompressMode::Jpeg { .. } => "_jpg",
            CompressMode::Webp { .. } => "_webp",
            CompressMode::Resize { .. } => "_resize",
        }
    } else {
        ""
    };

    let total = req.paths.len();
    let mut results = Vec::with_capacity(total);

    for (index, p) in req.paths.into_iter().enumerate() {
        if is_cancelled() {
            break;
        }

        progress_cb(ProgressEvent {
            index,
            total,
            path: p.clone(),
            result: None,
        });

        let path = PathBuf::from(&p);
        let path_str = p.clone();
        let run = || -> Result<(u64, u64, PathBuf), ImageOpError> {
            match &req.mode {
                CompressMode::PngLossless { level } => {
                    let out = dest_path(&path, out_dir, "png", tag);
                    let r = compress_png_lossless(&path, &out, *level)?;
                    Ok((r.0, r.1, out))
                }
                CompressMode::Jpeg { quality } => {
                    let out = dest_path(&path, out_dir, "jpg", tag);
                    let r = compress_jpeg(&path, &out, *quality)?;
                    Ok((r.0, r.1, out))
                }
                CompressMode::Webp { quality, lossless } => {
                    let out = dest_path(&path, out_dir, "webp", tag);
                    let r = encode_webp(&path, &out, *quality, *lossless)?;
                    Ok((r.0, r.1, out))
                }
                CompressMode::Resize { width, height } => {
                    let ext = extension_lower(&path).unwrap_or_else(|| "png".to_string());
                    let out = dest_path(&path, out_dir, &ext, tag);
                    let r = resize_image_only_shrink(&path, &out, *width, *height)?;
                    Ok((r.0, r.1, out))
                }
            }
        };

        let result = match run() {
            Ok((ob, nb, outp)) => FileProcessResult {
                path: path_str,
                success: true,
                message: None,
                original_bytes: Some(ob),
                output_bytes: Some(nb),
                output_path: Some(outp.to_string_lossy().into_owned()),
            },
            Err(e) => FileProcessResult {
                path: path_str,
                success: false,
                message: Some(e.to_string()),
                original_bytes: None,
                output_bytes: None,
                output_path: None,
            },
        };

        progress_cb(ProgressEvent {
            index,
            total,
            path: p,
            result: Some(result.clone()),
        });

        results.push(result);
    }

    results
}
