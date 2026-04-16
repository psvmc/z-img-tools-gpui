use std::path::Path;

const IMG_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "tif", "tiff"];
const PNG_ONLY: &[&str] = &["png"];
const JPEG_ONLY: &[&str] = &["jpg", "jpeg"];

fn allowed_extensions(mode: &str) -> &'static [&'static str] {
    match mode {
        "png" => PNG_ONLY,
        "jpeg" => JPEG_ONLY,
        _ => IMG_EXTENSIONS,
    }
}

pub fn scan_dir_images(dir: &str, mode: &str) -> Vec<String> {
    let dir_path = Path::new(dir);
    if !dir_path.is_dir() {
        return vec![];
    }

    let exts = allowed_extensions(mode);
    let mut results = Vec::new();

    if let Ok(entries) = std::fs::read_dir(dir_path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase());
            if let Some(ext) = ext {
                if exts.contains(&ext.as_str()) {
                    results.push(path.to_string_lossy().into_owned());
                }
            }
        }
    }

    results.sort();
    results
}
