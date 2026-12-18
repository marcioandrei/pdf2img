use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=src/jpx_wrapper.c");
    println!("cargo:rerun-if-changed=assets/pdf2img.ico");
    println!("cargo:rerun-if-changed=assets/icon_256.png");

    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let opj_root = manifest_dir
        .join("third_party")
        .join("openjpeg")
        .join("openjpeg-v2.5.4-windows-x64");
    let opj_include = opj_root.join("include").join("openjpeg-2.5");
    let opj_lib = opj_root.join("lib");

    // Compile our tiny C wrapper for OpenJPEG 2.5 (JPX/JP2 encoding with Unicode paths)
    cc::Build::new()
        .file("src/jpx_wrapper.c")
        .include(&opj_include)
        .warnings(false)
        .compile("jpx_wrapper");

    println!("cargo:rustc-link-search=native={}", opj_lib.display());
    println!("cargo:rustc-link-lib=dylib=openjp2");

    // Embed Windows application icon and copyright/version metadata in pdf2img.exe
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon_with_id("assets/pdf2img.ico", "1");
        res.set("ProductName", "pdf2img");
        res.set(
            "FileDescription",
            "pdf2img — Visualizador rápido, exportador de páginas e extrator de imagens PDF",
        );
        res.set("LegalCopyright", "© 2026 Márcio Guimarães");
        res.set("CompanyName", "Márcio Guimarães");
        res.set("OriginalFilename", "pdf2img.exe");
        res.set("InternalName", "pdf2img");
        res.compile().expect("Failed to compile Windows resources");
    }
}
