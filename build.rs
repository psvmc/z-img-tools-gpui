fn main() {
    println!("cargo:rerun-if-changed=icons/icon.ico");

    #[cfg(windows)]
    {
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("icons/icon.ico");
        resource.set("CompanyName", "psvmc");
        resource.set("ProductName", "图片压缩转换");
        resource.set("FileDescription", "图片压缩转换");
        resource.set("LegalCopyright", "© psvmc");
        resource.set("FileVersion", env!("CARGO_PKG_VERSION"));
        resource.set("ProductVersion", env!("CARGO_PKG_VERSION"));
        if let Err(error) = resource.compile() {
            println!("cargo:warning=嵌入 Windows 图标失败（已跳过）：{error}");
        }
    }
}
