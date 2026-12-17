use crate::config::OutputFormat;
use anyhow::{anyhow, Context, Result};
use jpeg_encoder::{ColorType, Encoder, SamplingFactor};
use std::fs::File;
use std::io::BufWriter;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

extern "C" {
    fn pdf2img_encode_jpx_rgb8(
        rgb: *const u8,
        width: u32,
        height: u32,
        out_path_utf16: *const u16,
        quality: i32,
    ) -> i32;
}

/// Composites an RGBA8 buffer onto a pure white background, returning RGB8.
pub fn rgba_to_rgb_white_bg(rgba: &[u8]) -> Vec<u8> {
    let npixels = rgba.len() / 4;
    let mut rgb = Vec::with_capacity(npixels * 3);
    for px in rgba.chunks_exact(4) {
        let a = px[3] as u32;
        if a == 255 {
            rgb.push(px[0]);
            rgb.push(px[1]);
            rgb.push(px[2]);
        } else if a == 0 {
            rgb.push(255);
            rgb.push(255);
            rgb.push(255);
        } else {
            let inv = 255 - a;
            let r = ((px[0] as u32 * a + 255 * inv) + 127) / 255;
            let g = ((px[1] as u32 * a + 255 * inv) + 127) / 255;
            let b = ((px[2] as u32 * a + 255 * inv) + 127) / 255;
            rgb.push(r as u8);
            rgb.push(g as u8);
            rgb.push(b as u8);
        }
    }
    rgb
}

/// Encodes RGB8 pixels to JPEG bytes with 4:4:4 subsampling for sharp text & graphics.
pub fn encode_jpg_bytes(rgb: &[u8], width: u32, height: u32, quality: u8) -> Result<Vec<u8>> {
    if width > u16::MAX as u32 || height > u16::MAX as u32 {
        return Err(anyhow!(
            "Dimensão {}x{} excede o limite máximo do formato JPG (65535 px)",
            width,
            height
        ));
    }
    let mut buf = Vec::with_capacity((width as usize * height as usize) / 4);
    let mut encoder = Encoder::new(&mut buf, quality.clamp(50, 100));
    encoder.set_sampling_factor(SamplingFactor::R_4_4_4);
    encoder
        .encode(rgb, width as u16, height as u16, ColorType::Rgb)
        .context("Falha ao codificar imagem JPG")?;
    Ok(buf)
}

/// Saves an RGB8 buffer to JPG with 4:4:4 subsampling.
pub fn save_rgb_as_jpg(
    rgb: &[u8],
    width: u32,
    height: u32,
    path: &Path,
    quality: u8,
) -> Result<()> {
    let bytes = encode_jpg_bytes(rgb, width, height, quality)?;
    std::fs::write(path, bytes).with_context(|| format!("Falha ao gravar {}", path.display()))?;
    Ok(())
}

/// Saves an RGB8 buffer as PNG (lossless, fast adaptive compression).
pub fn save_rgb_as_png(rgb: &[u8], width: u32, height: u32, path: &Path) -> Result<()> {
    let file =
        File::create(path).with_context(|| format!("Falha ao criar {}", path.display()))?;
    let w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder
        .write_header()
        .context("Falha ao iniciar cabeçalho PNG")?;
    writer
        .write_image_data(rgb)
        .context("Falha ao gravar dados PNG")?;
    Ok(())
}

/// Saves an RGBA8 buffer as PNG preserving full alpha transparency.
pub fn save_rgba_as_png(rgba: &[u8], width: u32, height: u32, path: &Path) -> Result<()> {
    let file =
        File::create(path).with_context(|| format!("Falha ao criar {}", path.display()))?;
    let w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder
        .write_header()
        .context("Falha ao iniciar cabeçalho PNG")?;
    writer
        .write_image_data(rgba)
        .context("Falha ao gravar dados PNG")?;
    Ok(())
}

/// Saves an RGB8 buffer as JPX (JPEG 2000 container via OpenJPEG 2.5).
pub fn save_rgb_as_jpx(
    rgb: &[u8],
    width: u32,
    height: u32,
    path: &Path,
    quality: u8,
) -> Result<()> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    let rc = unsafe {
        pdf2img_encode_jpx_rgb8(
            rgb.as_ptr(),
            width,
            height,
            wide.as_ptr(),
            quality as i32,
        )
    };
    if rc != 0 {
        return Err(anyhow!(
            "Falha ao codificar imagem JPX (OpenJPEG código {})",
            rc
        ));
    }
    Ok(())
}

/// Saves an RGB8 buffer in the selected OutputFormat.
pub fn save_rgb_image(
    rgb: &[u8],
    width: u32,
    height: u32,
    path: &Path,
    format: OutputFormat,
    quality: u8,
) -> Result<()> {
    match format {
        OutputFormat::Jpg => save_rgb_as_jpg(rgb, width, height, path, quality),
        OutputFormat::Png => save_rgb_as_png(rgb, width, height, path),
        OutputFormat::Jpx => save_rgb_as_jpx(rgb, width, height, path, quality),
    }
}
