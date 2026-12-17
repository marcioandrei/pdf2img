use anyhow::{anyhow, Context, Result};
use directories::ProjectDirs;
use pdfium_render::prelude::*;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Appends a diagnostic line to `%APPDATA%\MarcioGuimaraes\pdf2img\pdf2img.log`.
pub fn log_diagnostic(msg: &str) {
    let Some(dirs) = ProjectDirs::from("br", "MarcioGuimaraes", "pdf2img") else {
        return;
    };
    let dir = dirs.config_dir();
    let _ = std::fs::create_dir_all(dir);
    let log_path = dir.join("pdf2img.log");
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log_path) {
        let _ = writeln!(f, "[{ts}] {msg}");
    }
}

/// Converts a Windows path to extended-length `\\?\` syntax when needed (> 240 chars)
/// so deeply nested folders never hit Windows MAX_PATH (260 chars).
pub fn to_windows_safe_path(path: &Path) -> PathBuf {
    let s = path.to_string_lossy();
    if s.starts_with(r"\\?\") || s.len() < 240 {
        return path.to_path_buf();
    }
    if let Some(unc) = s.strip_prefix(r"\\") {
        PathBuf::from(format!(r"\\?\UNC\{unc}"))
    } else if s.len() >= 2 && s.as_bytes()[1] == b':' {
        PathBuf::from(format!(r"\\?\{s}"))
    } else {
        path.to_path_buf()
    }
}

/// Resolves and binds `pdfium.dll` from next to the executable, workspace third_party, or system.
pub fn init_pdfium() -> Result<Pdfium> {
    let mut candidate_dirs: Vec<PathBuf> = Vec::new();

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidate_dirs.push(exe_dir.to_path_buf());
            // When running via `cargo run` from target/debug or target/release
            if let Some(target_dir) = exe_dir.parent() {
                if let Some(root_dir) = target_dir.parent() {
                    candidate_dirs.push(root_dir.join("third_party").join("bin"));
                }
            }
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        candidate_dirs.push(cwd.join("third_party").join("bin"));
        candidate_dirs.push(cwd);
    }

    for dir in &candidate_dirs {
        let lib_path = Pdfium::pdfium_platform_library_name_at_path(dir);
        if lib_path.exists() {
            if let Ok(bindings) = Pdfium::bind_to_library(&lib_path) {
                return Ok(Pdfium::new(bindings));
            }
        }
    }

    let bindings = Pdfium::bind_to_system_library().map_err(|e| {
        let msg = format!(
            "Não foi possível carregar pdfium.dll (verifique se pdfium.dll está na mesma pasta do pdf2img.exe): {e}"
        );
        log_diagnostic(&msg);
        anyhow!(msg)
    })?;
    Ok(Pdfium::new(bindings))
}

#[derive(Debug, Clone)]
pub struct RenderedRgba {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
pub struct PageSizePt {
    pub width_pt: f32,
    pub height_pt: f32,
}

impl PageSizePt {
    pub fn width_mm(self) -> f32 {
        self.width_pt * 25.4 / 72.0
    }

    pub fn height_mm(self) -> f32 {
        self.height_pt * 25.4 / 72.0
    }
}

/// Computes destination folder `<pdf_dir>/<pdf_stem>` (sanitizing Windows trailing dots/spaces
/// and handling long paths) and creates it.
pub fn output_dir_for_pdf(pdf_path: &Path) -> Result<PathBuf> {
    let parent = pdf_path
        .parent()
        .ok_or_else(|| anyhow!("Caminho inválido para o PDF: {}", pdf_path.display()))?;
    let raw_stem = pdf_path
        .file_stem()
        .ok_or_else(|| {
            anyhow!(
                "Não foi possível determinar o nome do arquivo: {}",
                pdf_path.display()
            )
        })?
        .to_string_lossy();

    // Windows disallows folder names ending with trailing spaces or dots
    let clean_stem = raw_stem.trim_end_matches(|c| c == '.' || c == ' ');
    let folder_name = if clean_stem.is_empty() {
        "pdf2img_saida"
    } else {
        clean_stem
    };

    let display_dir = parent.join(folder_name);
    let safe_dir = to_windows_safe_path(&display_dir);
    std::fs::create_dir_all(&safe_dir)
        .with_context(|| format!("Falha ao criar pasta de destino: {}", display_dir.display()))?;
    Ok(display_dir)
}

/// Renders a single PDF page to RGBA8 at target pixel width/height (white background).
pub fn render_page_rgba(
    page: &PdfPage<'_>,
    target_width: u32,
    target_height: u32,
) -> Result<RenderedRgba> {
    let w = target_width.clamp(16, 12_000) as i32;
    let h = target_height.clamp(16, 12_000) as i32;

    let config = PdfRenderConfig::new()
        .set_target_width(w)
        .set_maximum_height(h)
        .render_form_data(true)
        .render_annotations(true)
        .set_clear_color(PdfColor::WHITE);

    let bitmap = page
        .render_with_config(&config)
        .map_err(|e| anyhow!("Falha ao renderizar página: {e}"))?;

    let width = bitmap.width() as u32;
    let height = bitmap.height() as u32;
    let rgba = bitmap.as_rgba_bytes();

    Ok(RenderedRgba {
        width,
        height,
        rgba,
    })
}

/// Computes target pixel dimensions for a page given a target DPI and a safe max side cap.
pub fn compute_target_pixels(size_pt: PageSizePt, dpi: f32, max_side_px: u32) -> (u32, u32) {
    let mut w = (size_pt.width_pt / 72.0 * dpi).round().max(16.0);
    let mut h = (size_pt.height_pt / 72.0 * dpi).round().max(16.0);
    let cap = max_side_px as f32;
    let max_dim = w.max(h);
    if max_dim > cap {
        let scale = cap / max_dim;
        w = (w * scale).round().max(16.0);
        h = (h * scale).round().max(16.0);
    }
    (w as u32, h as u32)
}

/// Estimates the best safe DPI for a page by checking native resolution of embedded raster images.
/// Returns a value between 300.0 and 600.0 DPI.
pub fn estimate_auto_dpi(page: &PdfPage<'_>) -> f32 {
    let mut max_effective_dpi: f32 = 0.0;
    let mut found_image = false;

    for obj in page.objects().iter() {
        inspect_object_dpi(&obj, &mut max_effective_dpi, &mut found_image);
    }

    if !found_image {
        // Pure vector page: render at 600 DPI (clamped by max_side_px)
        return 600.0;
    }

    max_effective_dpi.clamp(300.0, 600.0)
}

fn inspect_object_dpi(obj: &PdfPageObject<'_>, max_dpi: &mut f32, found_image: &mut bool) {
    match obj {
        PdfPageObject::Image(img) => {
            if let Ok(bounds) = img.bounds() {
                let w_pt = bounds.width().value.abs();
                let h_pt = bounds.height().value.abs();
                if w_pt > 4.0 && h_pt > 4.0 {
                    if let Ok((px_w, px_h)) = img.width().and_then(|w| Ok((w, img.height()?))) {
                        if px_w > 0 && px_h > 0 {
                            *found_image = true;
                            let dpi_x = (px_w as f32) / (w_pt / 72.0);
                            let dpi_y = (px_h as f32) / (h_pt / 72.0);
                            *max_dpi = max_dpi.max(dpi_x.max(dpi_y));
                        }
                    }
                }
            }
        }
        PdfPageObject::XObjectForm(form) => {
            for child in form.iter() {
                inspect_object_dpi(&child, max_dpi, found_image);
            }
        }
        _ => {}
    }
}
