use super::types::{IconGenTarget, ImageOpError};
use image::ImageFormat;
use std::fs;
use std::io::Cursor;
use std::io::Write;
use std::path::Path;

/// ICO 内嵌尺寸（Windows / Tauri / Electron 常用）
const ICO_EMBED_SIZES: [u32; 6] = [16, 32, 48, 64, 128, 256];

/// Wails 托盘 ICO 内嵌尺寸（Windows 按 DPI 选用）
const TRAY_ICO_EMBED_SIZES: [u32; 6] = [16, 20, 24, 32, 48, 64];

/// 图标规格定义
#[derive(Debug, Clone)]
pub struct IconSpec {
    pub width: u32,
    pub height: u32,
    pub filename: String,
}

/// Tauri 平台 PNG 图标规格
pub fn get_tauri_png_icon_specs() -> Vec<IconSpec> {
    vec![
        IconSpec {
            width: 32,
            height: 32,
            filename: "32x32.png".to_string(),
        },
        IconSpec {
            width: 128,
            height: 128,
            filename: "128x128.png".to_string(),
        },
        IconSpec {
            width: 256,
            height: 256,
            filename: "128x128@2x.png".to_string(),
        },
        IconSpec {
            width: 30,
            height: 30,
            filename: "Square30x30Logo.png".to_string(),
        },
        IconSpec {
            width: 44,
            height: 44,
            filename: "Square44x44Logo.png".to_string(),
        },
        IconSpec {
            width: 71,
            height: 71,
            filename: "Square71x71Logo.png".to_string(),
        },
        IconSpec {
            width: 89,
            height: 89,
            filename: "Square89x89Logo.png".to_string(),
        },
        IconSpec {
            width: 107,
            height: 107,
            filename: "Square107x107Logo.png".to_string(),
        },
        IconSpec {
            width: 142,
            height: 142,
            filename: "Square142x142Logo.png".to_string(),
        },
        IconSpec {
            width: 150,
            height: 150,
            filename: "Square150x150Logo.png".to_string(),
        },
        IconSpec {
            width: 284,
            height: 284,
            filename: "Square284x284Logo.png".to_string(),
        },
        IconSpec {
            width: 310,
            height: 310,
            filename: "Square310x310Logo.png".to_string(),
        },
        IconSpec {
            width: 310,
            height: 310,
            filename: "StoreLogo.png".to_string(),
        },
        IconSpec {
            width: 128,
            height: 128,
            filename: "icon.png".to_string(),
        },
    ]
}

/// Android 平台 PNG 图标规格（常规密度目录 + Play Store 512）
pub fn get_android_png_icon_specs() -> Vec<IconSpec> {
    vec![
        IconSpec {
            width: 48,
            height: 48,
            filename: "mipmap-mdpi/ic_launcher.png".to_string(),
        },
        IconSpec {
            width: 72,
            height: 72,
            filename: "mipmap-hdpi/ic_launcher.png".to_string(),
        },
        IconSpec {
            width: 96,
            height: 96,
            filename: "mipmap-xhdpi/ic_launcher.png".to_string(),
        },
        IconSpec {
            width: 144,
            height: 144,
            filename: "mipmap-xxhdpi/ic_launcher.png".to_string(),
        },
        IconSpec {
            width: 192,
            height: 192,
            filename: "mipmap-xxxhdpi/ic_launcher.png".to_string(),
        },
        IconSpec {
            width: 48,
            height: 48,
            filename: "mipmap-mdpi/ic_launcher_round.png".to_string(),
        },
        IconSpec {
            width: 72,
            height: 72,
            filename: "mipmap-hdpi/ic_launcher_round.png".to_string(),
        },
        IconSpec {
            width: 96,
            height: 96,
            filename: "mipmap-xhdpi/ic_launcher_round.png".to_string(),
        },
        IconSpec {
            width: 144,
            height: 144,
            filename: "mipmap-xxhdpi/ic_launcher_round.png".to_string(),
        },
        IconSpec {
            width: 192,
            height: 192,
            filename: "mipmap-xxxhdpi/ic_launcher_round.png".to_string(),
        },
        IconSpec {
            width: 512,
            height: 512,
            filename: "play-store-icon.png".to_string(),
        },
    ]
}

/// Flutter 工程 `android/app/src/main/res/` 下的 mipmap（与 `flutter create` 一致，不含 Play 商店单独 512）
pub fn get_flutter_android_png_icon_specs() -> Vec<IconSpec> {
    const P: &str = "android/app/src/main/res/";
    vec![
        IconSpec {
            width: 48,
            height: 48,
            filename: format!("{P}mipmap-mdpi/ic_launcher.png"),
        },
        IconSpec {
            width: 72,
            height: 72,
            filename: format!("{P}mipmap-hdpi/ic_launcher.png"),
        },
        IconSpec {
            width: 96,
            height: 96,
            filename: format!("{P}mipmap-xhdpi/ic_launcher.png"),
        },
        IconSpec {
            width: 144,
            height: 144,
            filename: format!("{P}mipmap-xxhdpi/ic_launcher.png"),
        },
        IconSpec {
            width: 192,
            height: 192,
            filename: format!("{P}mipmap-xxxhdpi/ic_launcher.png"),
        },
        IconSpec {
            width: 48,
            height: 48,
            filename: format!("{P}mipmap-mdpi/ic_launcher_round.png"),
        },
        IconSpec {
            width: 72,
            height: 72,
            filename: format!("{P}mipmap-hdpi/ic_launcher_round.png"),
        },
        IconSpec {
            width: 96,
            height: 96,
            filename: format!("{P}mipmap-xhdpi/ic_launcher_round.png"),
        },
        IconSpec {
            width: 144,
            height: 144,
            filename: format!("{P}mipmap-xxhdpi/ic_launcher_round.png"),
        },
        IconSpec {
            width: 192,
            height: 192,
            filename: format!("{P}mipmap-xxxhdpi/ic_launcher_round.png"),
        },
    ]
}

/// Flutter 默认模板 `ios/Runner/Assets.xcassets/AppIcon.appiconset/`（与官方模板一致，15 个 PNG）
pub fn get_flutter_ios_appicon_specs() -> Vec<IconSpec> {
    const D: &str = "ios/Runner/Assets.xcassets/AppIcon.appiconset/";
    vec![
        IconSpec {
            width: 40,
            height: 40,
            filename: format!("{D}Icon-App-20x20@2x.png"),
        },
        IconSpec {
            width: 60,
            height: 60,
            filename: format!("{D}Icon-App-20x20@3x.png"),
        },
        IconSpec {
            width: 29,
            height: 29,
            filename: format!("{D}Icon-App-29x29@1x.png"),
        },
        IconSpec {
            width: 58,
            height: 58,
            filename: format!("{D}Icon-App-29x29@2x.png"),
        },
        IconSpec {
            width: 87,
            height: 87,
            filename: format!("{D}Icon-App-29x29@3x.png"),
        },
        IconSpec {
            width: 80,
            height: 80,
            filename: format!("{D}Icon-App-40x40@2x.png"),
        },
        IconSpec {
            width: 120,
            height: 120,
            filename: format!("{D}Icon-App-40x40@3x.png"),
        },
        IconSpec {
            width: 120,
            height: 120,
            filename: format!("{D}Icon-App-60x60@2x.png"),
        },
        IconSpec {
            width: 180,
            height: 180,
            filename: format!("{D}Icon-App-60x60@3x.png"),
        },
        IconSpec {
            width: 20,
            height: 20,
            filename: format!("{D}Icon-App-20x20@1x.png"),
        },
        IconSpec {
            width: 40,
            height: 40,
            filename: format!("{D}Icon-App-40x40@1x.png"),
        },
        IconSpec {
            width: 76,
            height: 76,
            filename: format!("{D}Icon-App-76x76@1x.png"),
        },
        IconSpec {
            width: 152,
            height: 152,
            filename: format!("{D}Icon-App-76x76@2x.png"),
        },
        IconSpec {
            width: 167,
            height: 167,
            filename: format!("{D}Icon-App-83.5x83.5@2x.png"),
        },
        IconSpec {
            width: 1024,
            height: 1024,
            filename: format!("{D}Icon-App-1024x1024@1x.png"),
        },
    ]
}

/// Flutter 默认模板 `macos/Runner/Assets.xcassets/AppIcon.appiconset/`
pub fn get_flutter_macos_appicon_specs() -> Vec<IconSpec> {
    const D: &str = "macos/Runner/Assets.xcassets/AppIcon.appiconset/";
    vec![
        IconSpec {
            width: 16,
            height: 16,
            filename: format!("{D}app_icon_16.png"),
        },
        IconSpec {
            width: 32,
            height: 32,
            filename: format!("{D}app_icon_32.png"),
        },
        IconSpec {
            width: 64,
            height: 64,
            filename: format!("{D}app_icon_64.png"),
        },
        IconSpec {
            width: 128,
            height: 128,
            filename: format!("{D}app_icon_128.png"),
        },
        IconSpec {
            width: 256,
            height: 256,
            filename: format!("{D}app_icon_256.png"),
        },
        IconSpec {
            width: 512,
            height: 512,
            filename: format!("{D}app_icon_512.png"),
        },
        IconSpec {
            width: 1024,
            height: 1024,
            filename: format!("{D}app_icon_1024.png"),
        },
    ]
}

/// Chrome 扩展 manifest `icons` 字段常用尺寸（`icons/icon16.png` 等）
pub fn get_chrome_plugin_icon_specs() -> Vec<IconSpec> {
    vec![
        IconSpec {
            width: 16,
            height: 16,
            filename: "icons/icon16.png".to_string(),
        },
        IconSpec {
            width: 32,
            height: 32,
            filename: "icons/icon32.png".to_string(),
        },
        IconSpec {
            width: 48,
            height: 48,
            filename: "icons/icon48.png".to_string(),
        },
        IconSpec {
            width: 128,
            height: 128,
            filename: "icons/icon128.png".to_string(),
        },
    ]
}

/// 独立「网页」目标：常见 favicon、Apple 主屏与 PWA manifest 用图（文件名与社区惯例一致）
pub fn get_web_icon_specs() -> Vec<IconSpec> {
    vec![
        IconSpec {
            width: 16,
            height: 16,
            filename: "favicon-16x16.png".to_string(),
        },
        IconSpec {
            width: 32,
            height: 32,
            filename: "favicon-32x32.png".to_string(),
        },
        IconSpec {
            width: 48,
            height: 48,
            filename: "favicon-48x48.png".to_string(),
        },
        IconSpec {
            width: 180,
            height: 180,
            filename: "apple-touch-icon.png".to_string(),
        },
        IconSpec {
            width: 192,
            height: 192,
            filename: "android-chrome-192x192.png".to_string(),
        },
        IconSpec {
            width: 512,
            height: 512,
            filename: "android-chrome-512x512.png".to_string(),
        },
    ]
}

/// Flutter Web 默认 `web/icons/`
pub fn get_flutter_web_icon_specs() -> Vec<IconSpec> {
    vec![
        IconSpec {
            width: 192,
            height: 192,
            filename: "web/icons/Icon-192.png".to_string(),
        },
        IconSpec {
            width: 512,
            height: 512,
            filename: "web/icons/Icon-512.png".to_string(),
        },
    ]
}

/// 与 Flutter 工具模板一致的 iOS `Contents.json`
const FLUTTER_IOS_APPICONSET_JSON: &str = r#"{
 "images" : [
 {
 "size" : "20x20",
 "idiom" : "iphone",
 "filename" : "Icon-App-20x20@2x.png",
 "scale" : "2x"
 },
 {
 "size" : "20x20",
 "idiom" : "iphone",
 "filename" : "Icon-App-20x20@3x.png",
 "scale" : "3x"
 },
 {
 "size" : "29x29",
 "idiom" : "iphone",
 "filename" : "Icon-App-29x29@1x.png",
 "scale" : "1x"
 },
 {
 "size" : "29x29",
 "idiom" : "iphone",
 "filename" : "Icon-App-29x29@2x.png",
 "scale" : "2x"
 },
 {
 "size" : "29x29",
 "idiom" : "iphone",
 "filename" : "Icon-App-29x29@3x.png",
 "scale" : "3x"
 },
 {
 "size" : "40x40",
 "idiom" : "iphone",
 "filename" : "Icon-App-40x40@2x.png",
 "scale" : "2x"
 },
 {
 "size" : "40x40",
 "idiom" : "iphone",
 "filename" : "Icon-App-40x40@3x.png",
 "scale" : "3x"
 },
 {
 "size" : "60x60",
 "idiom" : "iphone",
 "filename" : "Icon-App-60x60@2x.png",
 "scale" : "2x"
 },
 {
 "size" : "60x60",
 "idiom" : "iphone",
 "filename" : "Icon-App-60x60@3x.png",
 "scale" : "3x"
 },
 {
 "size" : "20x20",
 "idiom" : "ipad",
 "filename" : "Icon-App-20x20@1x.png",
 "scale" : "1x"
 },
 {
 "size" : "20x20",
 "idiom" : "ipad",
 "filename" : "Icon-App-20x20@2x.png",
 "scale" : "2x"
 },
 {
 "size" : "29x29",
 "idiom" : "ipad",
 "filename" : "Icon-App-29x29@1x.png",
 "scale" : "1x"
 },
 {
 "size" : "29x29",
 "idiom" : "ipad",
 "filename" : "Icon-App-29x29@2x.png",
 "scale" : "2x"
 },
 {
 "size" : "40x40",
 "idiom" : "ipad",
 "filename" : "Icon-App-40x40@1x.png",
 "scale" : "1x"
 },
 {
 "size" : "40x40",
 "idiom" : "ipad",
 "filename" : "Icon-App-40x40@2x.png",
 "scale" : "2x"
 },
 {
 "size" : "76x76",
 "idiom" : "ipad",
 "filename" : "Icon-App-76x76@1x.png",
 "scale" : "1x"
 },
 {
 "size" : "76x76",
 "idiom" : "ipad",
 "filename" : "Icon-App-76x76@2x.png",
 "scale" : "2x"
 },
 {
 "size" : "83.5x83.5",
 "idiom" : "ipad",
 "filename" : "Icon-App-83.5x83.5@2x.png",
 "scale" : "2x"
 },
 {
 "size" : "1024x1024",
 "idiom" : "ios-marketing",
 "filename" : "Icon-App-1024x1024@1x.png",
 "scale" : "1x"
 }
 ],
 "info" : {
 "version" : 1,
 "author" : "xcode"
 }
}"#;

/// 与 Flutter 工具模板一致的 macOS `Contents.json`
const FLUTTER_MACOS_APPICONSET_JSON: &str = r#"{
 "images" : [
 {
 "size" : "16x16",
 "idiom" : "mac",
 "filename" : "app_icon_16.png",
 "scale" : "1x"
 },
 {
 "size" : "16x16",
 "idiom" : "mac",
 "filename" : "app_icon_32.png",
 "scale" : "2x"
 },
 {
 "size" : "32x32",
 "idiom" : "mac",
 "filename" : "app_icon_32.png",
 "scale" : "1x"
 },
 {
 "size" : "32x32",
 "idiom" : "mac",
 "filename" : "app_icon_64.png",
 "scale" : "2x"
 },
 {
 "size" : "128x128",
 "idiom" : "mac",
 "filename" : "app_icon_128.png",
 "scale" : "1x"
 },
 {
 "size" : "128x128",
 "idiom" : "mac",
 "filename" : "app_icon_256.png",
 "scale" : "2x"
 },
 {
 "size" : "256x256",
 "idiom" : "mac",
 "filename" : "app_icon_256.png",
 "scale" : "1x"
 },
 {
 "size" : "256x256",
 "idiom" : "mac",
 "filename" : "app_icon_512.png",
 "scale" : "2x"
 },
 {
 "size" : "512x512",
 "idiom" : "mac",
 "filename" : "app_icon_512.png",
 "scale" : "1x"
 },
 {
 "size" : "512x512",
 "idiom" : "mac",
 "filename" : "app_icon_1024.png",
 "scale" : "2x"
 }
 ],
 "info" : {
 "version" : 1,
 "author" : "xcode"
 }
}"#;

fn write_utf8_file(
    output_dir: &Path,
    relative_path: &str,
    contents: &str,
) -> Result<(String, u64), ImageOpError> {
    let path = output_dir.join(relative_path);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, contents.as_bytes())?;
    let file_size = fs::metadata(&path)?.len();
    Ok((relative_path.to_string(), file_size))
}

/// 生成给定规格列表中的 PNG 图标到指定目录
pub fn generate_png_icons(
    img: &image::DynamicImage,
    output_dir: &Path,
    specs: &[IconSpec],
) -> Result<Vec<(String, u64)>, ImageOpError> {
    let mut results = Vec::new();

    for spec in specs {
        let output_path = output_dir.join(&spec.filename);
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let resized = img.resize_to_fill(
            spec.width,
            spec.height,
            image::imageops::FilterType::Lanczos3,
        );
        resized.save_with_format(&output_path, ImageFormat::Png)?;
        let file_size = fs::metadata(&output_path)?.len();
        results.push((spec.filename.clone(), file_size));
    }

    Ok(results)
}

/// 生成多尺寸 `.ico`（相对 `output_dir` 的路径，自动创建父目录）
pub fn generate_ico_named(
    img: &image::DynamicImage,
    output_dir: &Path,
    relative_path: &str,
) -> Result<(String, u64), ImageOpError> {
    generate_ico_named_with_sizes(img, output_dir, relative_path, &ICO_EMBED_SIZES)
}

/// 生成指定尺寸列表的多尺寸 `.ico`
pub fn generate_ico_named_with_sizes(
    img: &image::DynamicImage,
    output_dir: &Path,
    relative_path: &str,
    sizes: &[u32],
) -> Result<(String, u64), ImageOpError> {
    let output_path = output_dir.join(relative_path);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);
    for &size in sizes {
        let resized = img.resize_to_fill(size, size, image::imageops::FilterType::Lanczos3);
        let rgba = resized.to_rgba8();
        let icon_image = ico::IconImage::from_rgba_data(size, size, rgba.into_raw());
        let entry =
            ico::IconDirEntry::encode(&icon_image).map_err(|e| ImageOpError::Ico(e.to_string()))?;
        icon_dir.add_entry(entry);
    }

    let file = fs::File::create(&output_path)?;
    icon_dir
        .write(file)
        .map_err(|e| ImageOpError::Ico(e.to_string()))?;

    let file_size = fs::metadata(&output_path)?.len();
    Ok((relative_path.to_string(), file_size))
}

/// 生成根目录下的 `icon.ico`
pub fn generate_ico(
    img: &image::DynamicImage,
    output_dir: &Path,
) -> Result<(String, u64), ImageOpError> {
    generate_ico_named(img, output_dir, "icon.ico")
}

/// 生成 `.icns`（相对 `output_dir` 的路径，自动创建父目录）
pub fn generate_icns_named(
    img: &image::DynamicImage,
    output_dir: &Path,
    relative_path: &str,
) -> Result<(String, u64), ImageOpError> {
    let output_path = output_dir.join(relative_path);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent)?;
    }

    // ICNS 标准尺寸类型
    let icns_sizes = [
        (16, "icp4"),   // 16x16
        (32, "icp5"),   // 32x32
        (64, "icp6"),   // 64x64
        (128, "ic07"),  // 128x128
        (256, "ic08"),  // 256x256
        (512, "ic09"),  // 512x512
        (1024, "ic10"), // 1024x1024
    ];

    // 创建 ICNS 文件
    let mut icns_data = Vec::new();

    // ICNS 文件头: 'icns' + size (placeholder) + family type
    icns_data
        .write_all(b"icns")
        .map_err(|e| ImageOpError::Io(e))?;
    icns_data
        .write_all(&[0u8; 4])
        .map_err(|e| ImageOpError::Io(e))?; // 占位符

    for &(size, family_type) in &icns_sizes {
        let resized = img.resize_to_fill(size, size, image::imageops::FilterType::Lanczos3);
        let rgba = resized.to_rgba8();

        // 将 PNG 编码到内存
        let mut png_data = Vec::new();
        let mut cursor = Cursor::new(&mut png_data);
        rgba.write_to(&mut cursor, ImageFormat::Png)?;

        // ICNS 元素: family type (4 bytes) + size (4 bytes) + data
        icns_data
            .write_all(family_type.as_bytes())
            .map_err(|e| ImageOpError::Io(e))?;
        let element_size = 8 + png_data.len() as u32;
        icns_data
            .write_all(&element_size.to_be_bytes())
            .map_err(|e| ImageOpError::Io(e))?;
        icns_data
            .write_all(&png_data)
            .map_err(|e| ImageOpError::Io(e))?;
    }

    // 更新文件大小
    let total_size = icns_data.len() as u32;
    icns_data[4..8].copy_from_slice(&total_size.to_be_bytes());

    let mut file = fs::File::create(&output_path)?;
    file.write_all(&icns_data)?;

    let file_size = fs::metadata(&output_path)?.len();
    Ok((relative_path.to_string(), file_size))
}

/// 生成根目录下的 `icon.icns`（macOS 图标）
pub fn generate_icns(
    img: &image::DynamicImage,
    output_dir: &Path,
) -> Result<(String, u64), ImageOpError> {
    generate_icns_named(img, output_dir, "icon.icns")
}

/// 与界面「目标平台」名称一致，作为所选输出目录下的第一层子目录名
fn icon_gen_platform_dir_name(target: IconGenTarget) -> &'static str {
    match target {
        IconGenTarget::Web => "Web",
        IconGenTarget::Tauri => "Tauri",
        IconGenTarget::Android => "Android",
        IconGenTarget::Flutter => "Flutter",
        IconGenTarget::Electron => "Electron",
        IconGenTarget::Wails => "Wails",
        IconGenTarget::ChromePlugin => "ChromePlugin",
    }
}

/// 生成所有图标到指定目录
pub fn generate_icons(
    input_path: &Path,
    output_dir: &Path,
    target: IconGenTarget,
) -> Result<Vec<(String, u64)>, ImageOpError> {
    // 读取源图片
    let img = image::open(input_path)?;

    let platform_dir = icon_gen_platform_dir_name(target);
    let out = output_dir.join(platform_dir);
    fs::create_dir_all(&out)?;

    let mut results = Vec::new();

    match target {
        IconGenTarget::Web => {
            let web_specs = get_web_icon_specs();
            let png_results = generate_png_icons(&img, &out, &web_specs)?;
            results.extend(png_results);
            results.push(generate_ico_named(&img, &out, "favicon.ico")?);
        }
        IconGenTarget::Tauri => {
            // Tauri: PNG 图标 + ICO + ICNS
            let tauri_specs = get_tauri_png_icon_specs();
            let png_results = generate_png_icons(&img, &out, &tauri_specs)?;
            results.extend(png_results);

            let ico_result = generate_ico(&img, &out)?;
            results.push(ico_result);

            let icns_result = generate_icns(&img, &out)?;
            results.push(icns_result);
        }
        IconGenTarget::Android => {
            // Android: 按不同密度目录输出 PNG 图标
            let android_specs = get_android_png_icon_specs();
            let png_results = generate_png_icons(&img, &out, &android_specs)?;
            results.extend(png_results);
        }
        IconGenTarget::Flutter => {
            // 与 Flutter 工程根目录对齐，便于整棵目录覆盖到现有项目
            let android_specs = get_flutter_android_png_icon_specs();
            results.extend(generate_png_icons(&img, &out, &android_specs)?);

            let ios_specs = get_flutter_ios_appicon_specs();
            results.extend(generate_png_icons(&img, &out, &ios_specs)?);
            results.push(write_utf8_file(
                &out,
                "ios/Runner/Assets.xcassets/AppIcon.appiconset/Contents.json",
                FLUTTER_IOS_APPICONSET_JSON,
            )?);

            let mac_specs = get_flutter_macos_appicon_specs();
            results.extend(generate_png_icons(&img, &out, &mac_specs)?);
            results.push(write_utf8_file(
                &out,
                "macos/Runner/Assets.xcassets/AppIcon.appiconset/Contents.json",
                FLUTTER_MACOS_APPICONSET_JSON,
            )?);

            let web_specs = get_flutter_web_icon_specs();
            results.extend(generate_png_icons(&img, &out, &web_specs)?);

            results.push(generate_ico_named(
                &img,
                &out,
                "windows/runner/resources/app_icon.ico",
            )?);
        }
        IconGenTarget::Electron => {
            // 与 electron-builder 常用文件名一致；输出在「Electron」子目录下，不再嵌套 build/
            let electron_png = vec![IconSpec {
                width: 512,
                height: 512,
                filename: "icon.png".to_string(),
            }];
            results.extend(generate_png_icons(&img, &out, &electron_png)?);
            results.push(generate_ico_named(&img, &out, "icon.ico")?);
            results.push(generate_icns_named(&img, &out, "icon.icns")?);
        }
        IconGenTarget::Wails => {
            // 与 Wails 工程 build/ 目录一致，便于整目录覆盖到项目 build/
            let wails_png = vec![
                IconSpec {
                    width: 512,
                    height: 512,
                    filename: "appicon.png".to_string(),
                },
                IconSpec {
                    width: 64,
                    height: 64,
                    filename: "trayicon.png".to_string(),
                },
            ];
            results.extend(generate_png_icons(&img, &out, &wails_png)?);
            results.push(generate_ico_named(&img, &out, "windows/icon.ico")?);
            results.push(generate_ico_named_with_sizes(
                &img,
                &out,
                "windows/trayicon.ico",
                &TRAY_ICO_EMBED_SIZES,
            )?);
            results.push(generate_icns_named(&img, &out, "darwin/icons.icns")?);
        }
        IconGenTarget::ChromePlugin => {
            let chrome_specs = get_chrome_plugin_icon_specs();
            let png_results = generate_png_icons(&img, &out, &chrome_specs)?;
            results.extend(png_results);
        }
    }

    let prefix = platform_dir;
    results = results
        .into_iter()
        .map(|(path, size)| (format!("{prefix}/{path}"), size))
        .collect();

    Ok(results)
}
