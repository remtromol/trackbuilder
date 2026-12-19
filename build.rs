fn main() {
    #[cfg(target_os = "windows")]
    {
        let icon_path = std::path::Path::new("assets/windows/icon.ico");
        if icon_path.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/windows/icon.ico");
            res.set("ProductName", "FIM Circuit Studio 3D");
            res.set("FileDescription", "Native 2D CAD + 3D PBR Motorsport Circuit Designer");
            if let Err(err) = res.compile() {
                println!("cargo:warning=winresource icon embed skipped: {err}");
            }
        }
    }
}
