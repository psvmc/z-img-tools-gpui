//! 与 UI 无关的纯工具函数

/// 参考源项目 Sidebar.vue 中 PNG 等级说明
pub(crate) fn png_level_hint(level: u8) -> &'static str {
    match level.clamp(1, 6) {
        1 => "快速 — 速度最快，压缩率较低",
        2 => "较快 — 速度与压缩率平衡偏快",
        3 => "标准 — 默认平衡方案",
        4 => "较强 — 压缩率较高，速度稍慢",
        5 => "强力 — 高压缩率，耗时较长",
        _ => "极限 — 最高压缩率，耗时最长",
    }
}

pub(crate) fn short_name(path: &str) -> String {
    path.replace('\\', "/")
        .split('/')
        .next_back()
        .unwrap_or(path)
        .to_string()
}

pub(crate) fn format_bytes_u64(v: u64) -> String {
    if v < 1024 {
        format!("{v} B")
    } else if v < 1024 * 1024 {
        format!("{:.1} KB", v as f64 / 1024.0)
    } else {
        format!("{:.2} MB", v as f64 / (1024.0 * 1024.0))
    }
}

/// JPG/WebP 质量：对齐到 60–100、步长 10
pub(crate) fn snap_quality_60_100(q: u8) -> u8 {
    let q = q.clamp(60, 100);
    let step = ((q - 60 + 5) / 10).min(4);
    60 + step * 10
}
