fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set("ProductName", "pdf2img");
        res.set(
            "FileDescription",
            "pdf2img — Extensão do Menu de Contexto Windows 11",
        );
        res.set("LegalCopyright", "© 2026 Márcio Guimarães");
        res.set("CompanyName", "Márcio Guimarães");
        res.set("OriginalFilename", "pdf2img_shell.dll");
        res.set("InternalName", "pdf2img_shell");
        res.compile().expect("Failed to compile shell_ext resources");
    }
}
