# 图片压缩转换（ZImgTools）

基于 [GPUI](https://github.com/zed-industries/zed) 的桌面图片处理工具，后端为 Rust，提供 PNG 无损压缩、JPG 压缩、格式互转（含 WebP 无损）、尺寸等比压缩与多平台图标生成。可执行文件名为 **ZImgTools**，仓库名为 `z-img-tools-gpui`。

## 功能概览

| 模式 | 说明 |
|------|------|
| **PNG 无损压缩** | 使用 oxipng，可调压缩等级（1–6），画质不变 |
| **JPG 压缩** | 可调质量（1–100），仅处理 jpg/jpeg |
| **格式互转** | PNG / JPG / WebP 任意互转；目标为 WebP 时支持无损模式 |
| **尺寸等比压缩** | 只缩小不放大；目标宽高可输入（其一可为 0 表示按另一边等比）；尺寸未变化时直接保留原文件，PNG 保留原色彩类型并做无损优化，JPG/WebP 自动选择不会比原文件更大的质量 |
| **图标生成** | 从一张 PNG 生成多尺寸图标：Web（favicon）、Tauri、Android、Flutter、Electron、Wails、Chrome 插件，按需输出 PNG / ICO / ICNS |

通用选项：

- **文件队列**：选择多个文件或整个文件夹（按当前模式过滤可处理图片）
- **输出目录**：可选；未指定时输出到源文件同目录
- **重命名输出**：可为输出文件名添加模式相关后缀
- **批量处理**：后台多线程并行执行，界面不阻塞；队列中显示每张图的处理状态，失败项直接显示具体原因
- **参数记忆**：模式、压缩等级/质量、重命名与输出目录保存在本地，下次启动自动恢复
- **应用内更新**：启动时自动检查并提示新版本，也可在设置中手动检查；确认后 Windows 可直接下载并安装

## 下载与安装

最新版本见 [Releases](https://github.com/psvmc/z-img-tools-gpui/releases/latest)，每个版本提供四种产物：

| 平台 | 产物 | 说明 |
|------|------|------|
| Windows | `z-img-tools-gpui-amd64-installer.exe` | NSIS 安装包，按当前用户安装，默认目录 `%LOCALAPPDATA%\Programs\z-img-tools-gpui`（可自选），安装后主程序为 `ZImgTools.exe`，创建开始菜单与桌面快捷方式，可在「应用和功能」中卸载 |
| macOS | `z-img-tools-gpui-macos-universal.zip` | arm64 + x86_64 通用包，解压后得到应用包，可拖入「应用程序」；未做公证（ad-hoc 签名），首次打开若被系统拦截，请右键「打开」，或执行 `xattr -dr com.apple.quarantine <应用路径>` |
| Linux | `z-img-tools-gpui.deb` / `z-img-tools-gpui.rpm` | 安装到 `/usr/bin/ZImgTools`，同时安装桌面启动项与 256×256 图标 |

应用启动时会自动检查 GitHub 最新版本；也可在应用内「设置 → 检查更新」手动检查。发现新版本后会弹出更新提示，确认即可直接下载并安装（Windows），macOS / Linux 会打开 Release 页面手动下载。

## 环境要求

- **Rust** 工具链（建议 stable，需支持 **Edition 2024**）
- **Windows**：CI 构建使用 Windows SDK 中的 `fxc.exe`（通过 `GPUI_FXC_PATH` 指定）与 `rc.exe`（嵌入 exe 图标与版本信息）；本机缺少 `rc.exe` 时构建仍可完成，但图标与版本资源会被跳过
- **macOS**：需要 Xcode Command Line Tools
- **Linux**：需要 wayland / x11 / fontconfig / freetype / vulkan / alsa 等开发包

## 编译与运行

```bash
cargo build --release
./target/release/ZImgTools        # Windows 为 target\release\ZImgTools.exe
```

直接运行（自动编译）：

```bash
cargo run --release
```

开发调试：

```bash
cargo check
cargo run
```

可执行文件名由 `Cargo.toml` 的 `[[bin]]` 指定（`name = "ZImgTools"`），包名仍为 `z-img-tools-gpui`。

## 发布

推送 `v*` 形式的标签会触发 `.github/workflows/release.yml`，在 Windows / macOS / Linux 三个平台并行构建，并汇总发布为一个 GitHub Release：

```bash
git tag -a v0.1.6 -m "v0.1.6"
git push github v0.1.6   # GitHub 远程，触发构建
git push origin v0.1.6   # Gitee 镜像
```

版本号统一取自 `Cargo.toml`，发布脚本据此填充安装包、Info.plist 与 deb/rpm 的版本信息；Release 说明由两个标签之间的提交记录自动生成。

## 使用说明

1. 在左侧选择处理模式，并按需调整等级 / 质量 / 宽高。
2. 点击 **「+ 图片」** 或 **「文件夹」** 加入队列；列表过长时可在文件区域内滚动查看。
3. 可选：**「输出目录」** 指定统一输出文件夹。
4. 点击 **「生成」** 执行批量任务；进行中可 **「停止处理」**。
5. 图标生成：切到 **「图标生成」** 模式，选择一张 PNG、指定目标平台，点击 **「生成图标」**，结果输出到「输出目录/<平台目录>」并逐项列出文件名与大小。
6. 底部状态栏显示当前提示与队列文件数量；应用启动时自动检查更新，也可在左下角「设置」中点击「检查更新」。

## 项目结构

```
src/
├── main.rs            # 入口：窗口、字体与资源初始化
├── app.rs             # 应用状态、模式定义、处理调度与更新流程
├── assets.rs          # 内嵌资源（界面使用的 SVG 图标）
├── update.rs          # GitHub Release 更新检查与安装包下载
├── ui/
│   ├── render.rs      # 整体布局
│   ├── sidebar.rs     # 左侧模式与参数面板
│   ├── file_queue.rs  # 文件队列与空态
│   ├── icon_gen.rs    # 图标生成页面
│   ├── dialogs.rs     # 确认框、设置与更新弹窗
│   ├── toast.rs       # 提示消息
│   └── theme.rs       # 配色与描边
├── backend/
│   ├── png_opt.rs     # PNG（oxipng）
│   ├── jpeg.rs        # JPEG 编码
│   ├── convert.rs     # 通用格式互转（含 WebP 无损）
│   ├── resize.rs      # 尺寸等比压缩
│   ├── icon_gen.rs    # 多平台图标生成（PNG / ICO / ICNS）
│   ├── scan.rs        # 目录扫描
│   ├── process.rs     # 批量调度与进度
│   └── types.rs       # 请求/结果类型、平台目标与取消控制
└── utils/             # 工具函数（文件名、字节格式化、参数提示等）

build/                 # 各平台打包配置
├── windows/installer.nsi
├── macos/Info.plist
└── linux/{nfpm.yaml, z-img-tools-gpui.desktop}

icons/                 # 应用图标（ico / icns / png）
```

## 依赖说明（主要）

| 依赖 | 用途 |
|------|------|
| `gpui` / `gpui-component` | 跨平台 GPU 加速 UI 与组件库 |
| `oxipng` | PNG 优化 |
| `image` | 图像解码与部分编码 |
| `webp` | WebP 编码 |
| `ico` | 生成 ICO 图标 |
| `rfd` | 系统原生文件/目录选择对话框 |
| `ureq` / `serde_json` | 更新检查与 Release 信息解析 |
| `futures` | 异步任务与进度通道 |
| `winresource`（构建依赖） | 嵌入 Windows exe 图标与版本信息 |

## 许可证

若未单独声明，以仓库内许可证文件为准；使用第三方库时请遵守其各自许可证。
