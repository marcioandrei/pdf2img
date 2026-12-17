use crate::config::{DpiPreset, OutputFormat};
use crate::image_codec::{rgba_to_rgb_white_bg, save_rgb_image};
use crate::pdf_engine::{
    compute_target_pixels, estimate_auto_dpi, init_pdfium, log_diagnostic, output_dir_for_pdf,
    render_page_rgba, to_windows_safe_path, PageSizePt,
};
use anyhow::{anyhow, Result};
use crossbeam_channel::bounded;
use pdfium_render::prelude::PdfDocument;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct ExportOptions {
    pub format: OutputFormat,
    pub dpi: DpiPreset,
    pub quality: u8,
}

#[derive(Debug, Clone)]
pub struct ExportProgress {
    pub current_page: usize,
    pub total_pages: usize,
    pub current_file: String,
    pub file_index: usize,
    pub total_files: usize,
}

#[derive(Debug, Clone)]
pub struct ExportSummary {
    pub pages_exported: usize,
    pub output_dirs: Vec<PathBuf>,
    pub cancelled: bool,
}

struct PageJob {
    rgb: Vec<u8>,
    width: u32,
    height: u32,
    out_path: PathBuf,
}

/// Exports all pages of an ALREADY-OPEN `PdfDocument` (safe for single-Pdfium GUI worker).
pub fn export_document_pages<F>(
    doc: &PdfDocument<'_>,
    pdf_path: &Path,
    file_index: usize,
    total_files: usize,
    options: &ExportOptions,
    cancel: &Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<(usize, PathBuf)>
where
    F: FnMut(ExportProgress),
{
    let file_name = pdf_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| pdf_path.display().to_string());

    let out_dir = output_dir_for_pdf(pdf_path)?;
    let total_pages = doc.pages().len() as usize;
    let pad = total_pages.to_string().len().max(3);
    let ext = options.format.extension();

    // Limit concurrent in-flight high-DPI RGB buffers to keep RAM bounded even on huge PDFs
    let num_workers = std::thread::available_parallelism()
        .map(|n| n.get().clamp(2, 6))
        .unwrap_or(4);

    let (tx, rx) = bounded::<PageJob>(num_workers);
    let completed_count = Arc::new(AtomicUsize::new(0));
    let first_err: Arc<Mutex<Option<anyhow::Error>>> = Arc::new(Mutex::new(None));

    let format = options.format;
    let quality = options.quality;

    std::thread::scope(|s| {
        for _ in 0..num_workers {
            let rx = rx.clone();
            let completed_count = Arc::clone(&completed_count);
            let first_err = Arc::clone(&first_err);
            let cancel = Arc::clone(cancel);
            s.spawn(move || {
                while let Ok(job) = rx.recv() {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let safe_path = to_windows_safe_path(&job.out_path);
                    if let Err(err) = save_rgb_image(
                        &job.rgb,
                        job.width,
                        job.height,
                        &safe_path,
                        format,
                        quality,
                    ) {
                        log_diagnostic(&format!("Export save error ({}): {err}", job.out_path.display()));
                        let mut guard = first_err.lock().unwrap();
                        if guard.is_none() {
                            *guard = Some(err);
                        }
                        break;
                    }
                    completed_count.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
        drop(rx);

        for idx in 0..total_pages {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            if first_err.lock().unwrap().is_some() {
                break;
            }

            let page = match doc.pages().get(idx as u16) {
                Ok(p) => p,
                Err(e) => {
                    let err = anyhow!("Falha ao carregar página {}: {e}", idx + 1);
                    log_diagnostic(&err.to_string());
                    let mut guard = first_err.lock().unwrap();
                    if guard.is_none() {
                        *guard = Some(err);
                    }
                    break;
                }
            };

            let size_pt = PageSizePt {
                width_pt: page.width().value,
                height_pt: page.height().value,
            };

            let target_dpi = match options.dpi {
                DpiPreset::Dpi150 => 150.0,
                DpiPreset::Dpi300 => 300.0,
                DpiPreset::Dpi600 => 600.0,
                DpiPreset::AutoMax => estimate_auto_dpi(&page),
            };

            let max_side_px = match options.dpi {
                DpiPreset::AutoMax => 10_000,
                _ => 12_000,
            };

            let (tw, th) = compute_target_pixels(size_pt, target_dpi, max_side_px);

            match render_page_rgba(&page, tw, th) {
                Ok(rendered) => {
                    let rgb = rgba_to_rgb_white_bg(&rendered.rgba);
                    let filename = format!("pagina_{:0width$}.{ext}", idx + 1, width = pad);
                    let out_path = out_dir.join(filename);
                    let job = PageJob {
                        rgb,
                        width: rendered.width,
                        height: rendered.height,
                        out_path,
                    };
                    if tx.send(job).is_err() {
                        break;
                    }
                }
                Err(err) => {
                    log_diagnostic(&format!("Export render error page {}: {err}", idx + 1));
                    let mut guard = first_err.lock().unwrap();
                    if guard.is_none() {
                        *guard = Some(err);
                    }
                    break;
                }
            }

            on_progress(ExportProgress {
                current_page: idx + 1,
                total_pages,
                current_file: file_name.clone(),
                file_index,
                total_files,
            });
        }

        drop(tx);
    });

    if let Some(err) = first_err.lock().unwrap().take() {
        return Err(err);
    }

    Ok((completed_count.load(Ordering::Relaxed), out_dir))
}

/// Exports all pages of one or more PDFs into `<pdf_dir>/<pdf_stem>/pagina_NNN.<ext>`.
/// Intended for standalone CLI / Shell mode (creates a single Pdfium instance).
pub fn export_pdfs<F>(
    pdf_paths: &[PathBuf],
    options: &ExportOptions,
    cancel: &Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<ExportSummary>
where
    F: FnMut(ExportProgress),
{
    let pdfium = init_pdfium()?;
    let mut output_dirs = Vec::with_capacity(pdf_paths.len());
    let mut total_exported = 0usize;
    let total_files = pdf_paths.len();

    for (file_index, pdf_path) in pdf_paths.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(ExportSummary {
                pages_exported: total_exported,
                output_dirs,
                cancelled: true,
            });
        }

        let safe_pdf = to_windows_safe_path(pdf_path);
        let doc = pdfium.load_pdf_from_file(&safe_pdf, None).map_err(|e| {
            let msg = format!("Falha ao abrir '{}': {e}", pdf_path.display());
            log_diagnostic(&msg);
            anyhow!(msg)
        })?;

        let (exported, out_dir) = export_document_pages(
            &doc,
            pdf_path,
            file_index + 1,
            total_files,
            options,
            cancel,
            &mut on_progress,
        )?;
        output_dirs.push(out_dir);
        total_exported += exported;
    }

    Ok(ExportSummary {
        pages_exported: total_exported,
        output_dirs,
        cancelled: cancel.load(Ordering::Relaxed),
    })
}
