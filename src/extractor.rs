use crate::config::OutputFormat;
use crate::image_codec::{
    encode_jpg_bytes, rgba_to_rgb_white_bg, save_rgb_as_jpx, save_rgb_as_png, save_rgba_as_png,
};
use crate::pdf_engine::{
    init_pdfium, log_diagnostic, output_dir_for_pdf, to_windows_safe_path,
};
use anyhow::{anyhow, Context, Result};
use image::imageops::FilterType;
use pdfium_render::prelude::*;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct ExtractOptions {
    pub format: OutputFormat,
    pub quality: u8,
    pub deduplicate: bool,
}

#[derive(Debug, Clone)]
pub struct ExtractProgress {
    pub current_page: usize,
    pub total_pages: usize,
    pub images_extracted: usize,
    #[allow(dead_code)]
    pub duplicates_skipped: usize,
    pub current_file: String,
    pub file_index: usize,
    pub total_files: usize,
}

#[derive(Debug, Clone)]
pub struct ExtractSummary {
    pub images_extracted: usize,
    pub duplicates_skipped: usize,
    pub output_dirs: Vec<PathBuf>,
    pub cancelled: bool,
}

enum ExtractedPayload {
    RawJpeg(Vec<u8>),
    DecodedRgba {
        width: u32,
        height: u32,
        rgba: Vec<u8>,
        has_transparency: bool,
    },
}

/// Checks if raw bytes are a standard 1- or 3-component JPEG (not CMYK/YCCK) so we can save
/// them directly without any recompression loss when output format is JPG.
fn is_safe_passthrough_jpeg(bytes: &[u8]) -> bool {
    if bytes.len() < 4 || bytes[0] != 0xFF || bytes[1] != 0xD8 {
        return false;
    }
    let mut i = 2usize;
    while i + 3 < bytes.len() {
        if bytes[i] != 0xFF {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i] == 0xFF {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marker = bytes[i];
        i += 1;

        if marker == 0xD8 || marker == 0xD9 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        if i + 1 >= bytes.len() {
            break;
        }
        let seg_len = u16::from_be_bytes([bytes[i], bytes[i + 1]]) as usize;
        if seg_len < 2 || i + seg_len > bytes.len() {
            break;
        }

        let is_sof = matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        );
        if is_sof {
            if seg_len >= 8 {
                let num_components = bytes[i + 7];
                return num_components == 1 || num_components == 3;
            }
            return false;
        }

        if marker == 0xDA {
            break;
        }

        i += seg_len;
    }
    false
}

fn extract_image_payload(
    img_obj: &PdfPageImageObject<'_>,
    doc: &PdfDocument<'_>,
    format: OutputFormat,
) -> Option<ExtractedPayload> {
    let has_transparency = img_obj.has_transparency();

    // 1. When target format is JPG, try native RGB/Gray JPEG passthrough (zero recompression loss!)
    if format == OutputFormat::Jpg && !has_transparency {
        let filters = img_obj.filters();
        let is_single_dct = filters.len() == 1
            && filters
                .get(0)
                .ok()
                .map(|f| f.name().eq_ignore_ascii_case("DCTDecode"))
                .unwrap_or(false);

        if is_single_dct {
            if let Ok(raw_bytes) = img_obj.get_raw_image_data() {
                if is_safe_passthrough_jpeg(&raw_bytes) {
                    return Some(ExtractedPayload::RawJpeg(raw_bytes));
                }
            }
        }
    }

    // 2. Decode at 100% native pixel resolution via PDFium, with full bidirectional fallback.
    let mut dyn_img = if has_transparency {
        img_obj
            .get_processed_image(doc)
            .or_else(|_| img_obj.get_raw_image())
            .ok()?
    } else {
        img_obj
            .get_raw_image()
            .or_else(|_| img_obj.get_processed_image(doc))
            .ok()?
    };

    let mut width = dyn_img.width();
    let mut height = dyn_img.height();
    if width < 2 || height < 2 {
        return None;
    }

    // JPEG specification hard limit is 65535 px per side
    if format == OutputFormat::Jpg {
        const MAX_JPG_SIDE: u32 = 65_000;
        if width > MAX_JPG_SIDE || height > MAX_JPG_SIDE {
            let scale = MAX_JPG_SIDE as f64 / (width.max(height) as f64);
            let nw = ((width as f64 * scale).round() as u32).max(2);
            let nh = ((height as f64 * scale).round() as u32).max(2);
            dyn_img = dyn_img.resize_exact(nw, nh, FilterType::Triangle);
            width = nw;
            height = nh;
        }
    }

    let rgba = dyn_img.to_rgba8().into_raw();
    Some(ExtractedPayload::DecodedRgba {
        width,
        height,
        rgba,
        has_transparency,
    })
}

fn payload_hash(payload: &ExtractedPayload) -> [u8; 32] {
    let mut hasher = Sha256::new();
    match payload {
        ExtractedPayload::RawJpeg(bytes) => {
            hasher.update(b"JPG");
            hasher.update(bytes);
        }
        ExtractedPayload::DecodedRgba {
            width,
            height,
            rgba,
            ..
        } => {
            hasher.update(b"RGBA");
            hasher.update(width.to_le_bytes());
            hasher.update(height.to_le_bytes());
            hasher.update(rgba);
        }
    }
    hasher.finalize().into()
}

fn save_extracted_payload(
    payload: ExtractedPayload,
    out_path: &Path,
    format: OutputFormat,
    quality: u8,
) -> Result<()> {
    match payload {
        ExtractedPayload::RawJpeg(bytes) => {
            std::fs::write(out_path, &bytes)
                .with_context(|| format!("Falha ao gravar {}", out_path.display()))?;
            Ok(())
        }
        ExtractedPayload::DecodedRgba {
            width,
            height,
            rgba,
            has_transparency,
        } => match format {
            OutputFormat::Jpg => {
                let rgb = rgba_to_rgb_white_bg(&rgba);
                let bytes = encode_jpg_bytes(&rgb, width, height, quality)?;
                std::fs::write(out_path, &bytes)
                    .with_context(|| format!("Falha ao gravar {}", out_path.display()))?;
                Ok(())
            }
            OutputFormat::Png => {
                if has_transparency {
                    save_rgba_as_png(&rgba, width, height, out_path)
                } else {
                    let rgb = rgba_to_rgb_white_bg(&rgba);
                    save_rgb_as_png(&rgb, width, height, out_path)
                }
            }
            OutputFormat::Jpx => {
                let rgb = rgba_to_rgb_white_bg(&rgba);
                save_rgb_as_jpx(&rgb, width, height, out_path, quality)
            }
        },
    }
}

fn collect_images_from_object(
    obj: &PdfPageObject<'_>,
    doc: &PdfDocument<'_>,
    options: &ExtractOptions,
    seen_hashes: &mut HashSet<[u8; 32]>,
    out_dir: &Path,
    page_num: usize,
    page_pad: usize,
    page_img_idx: &mut usize,
    extracted_total: &mut usize,
    duplicates_total: &mut usize,
) -> Result<()> {
    match obj {
        PdfPageObject::Image(img_obj) => {
            if let Some(payload) = extract_image_payload(img_obj, doc, options.format) {
                if options.deduplicate {
                    let hash = payload_hash(&payload);
                    if !seen_hashes.insert(hash) {
                        *duplicates_total += 1;
                        return Ok(());
                    }
                }
                *page_img_idx += 1;
                let ext = options.format.extension();
                let filename = format!(
                    "imagem_p{:0pwidth$}_{:03}.{ext}",
                    page_num,
                    *page_img_idx,
                    pwidth = page_pad
                );
                let out_path = to_windows_safe_path(&out_dir.join(filename));
                if let Err(e) =
                    save_extracted_payload(payload, &out_path, options.format, options.quality)
                {
                    log_diagnostic(&format!(
                        "Failed saving extracted image {}: {e}",
                        out_path.display()
                    ));
                    return Err(e);
                }
                *extracted_total += 1;
            }
        }
        PdfPageObject::XObjectForm(form_obj) => {
            for child in form_obj.iter() {
                collect_images_from_object(
                    &child,
                    doc,
                    options,
                    seen_hashes,
                    out_dir,
                    page_num,
                    page_pad,
                    page_img_idx,
                    extracted_total,
                    duplicates_total,
                )?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Extracts all embedded images from an ALREADY-OPEN `PdfDocument` in the selected format
/// (JPG, PNG, or JPX) at full native resolution.
pub fn extract_images_from_document<F>(
    doc: &PdfDocument<'_>,
    pdf_path: &Path,
    file_index: usize,
    total_files: usize,
    options: &ExtractOptions,
    cancel: &Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<(usize, usize, PathBuf)>
where
    F: FnMut(ExtractProgress),
{
    let file_name = pdf_path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| pdf_path.display().to_string());

    let out_dir = output_dir_for_pdf(pdf_path)?;
    let total_pages = doc.pages().len() as usize;
    let page_pad = total_pages.to_string().len().max(3);
    let mut seen_hashes: HashSet<[u8; 32]> = HashSet::new();
    let mut extracted_total = 0usize;
    let mut duplicates_total = 0usize;

    for idx in 0..total_pages {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let page = match doc.pages().get(idx as u16) {
            Ok(p) => p,
            Err(e) => {
                log_diagnostic(&format!("Skipping unreadable page {}: {e}", idx + 1));
                continue;
            }
        };
        let mut page_img_idx = 0usize;
        for obj in page.objects().iter() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            collect_images_from_object(
                &obj,
                doc,
                options,
                &mut seen_hashes,
                &out_dir,
                idx + 1,
                page_pad,
                &mut page_img_idx,
                &mut extracted_total,
                &mut duplicates_total,
            )?;
        }

        on_progress(ExtractProgress {
            current_page: idx + 1,
            total_pages,
            images_extracted: extracted_total,
            duplicates_skipped: duplicates_total,
            current_file: file_name.clone(),
            file_index,
            total_files,
        });
    }

    Ok((extracted_total, duplicates_total, out_dir))
}

/// Extracts all embedded images from one or more PDFs at full native resolution
/// into `<pdf_dir>/<pdf_stem>/imagem_pNNN_MMM.<ext>`.
pub fn extract_images_from_pdfs<F>(
    pdf_paths: &[PathBuf],
    options: &ExtractOptions,
    cancel: &Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<ExtractSummary>
where
    F: FnMut(ExtractProgress),
{
    let pdfium = init_pdfium()?;
    let mut output_dirs = Vec::with_capacity(pdf_paths.len());
    let mut total_extracted = 0usize;
    let mut total_duplicates = 0usize;
    let total_files = pdf_paths.len();

    for (file_index, pdf_path) in pdf_paths.iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Ok(ExtractSummary {
                images_extracted: total_extracted,
                duplicates_skipped: total_duplicates,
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

        let (ext_count, dup_count, out_dir) = extract_images_from_document(
            &doc,
            pdf_path,
            file_index + 1,
            total_files,
            options,
            cancel,
            &mut on_progress,
        )?;
        output_dirs.push(out_dir);
        total_extracted += ext_count;
        total_duplicates += dup_count;
    }

    Ok(ExtractSummary {
        images_extracted: total_extracted,
        duplicates_skipped: total_duplicates,
        output_dirs,
        cancelled: cancel.load(Ordering::Relaxed),
    })
}
