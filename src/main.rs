#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod constants;
mod exporter;
mod extractor;
mod image_codec;
mod pdf_engine;
mod progress_ui;
mod ui_common;

use crate::app::Pdf2ImgApp;
use crate::config::{AppConfig, DpiPreset, OutputFormat};
use crate::constants::window_title;
use crate::exporter::{export_pdfs, ExportOptions};
use crate::extractor::{extract_images_from_pdfs, ExtractOptions};
use crate::progress_ui::{ShellAction, ShellProgressApp};
use crate::ui_common::load_app_icon;
use clap::Parser;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[derive(Parser, Debug)]
#[command(
    name = "pdf2img",
    version = "1.0.0",
    author = "Márcio Guimarães",
    about = "Visualizador rápido de PDF, exportador de páginas e extrator de imagens."
)]
struct Cli {
    /// Exporta todas as páginas dos PDFs informados para imagem
    #[arg(long)]
    export_pages: bool,

    /// Extrai todas as imagens embutidas dos PDFs informados em JPG
    #[arg(long)]
    extract_images: bool,

    /// Formato de saída para --export-pages (jpg, png, jpx)
    #[arg(long)]
    format: Option<String>,

    /// Resolução em DPI para --export-pages (ex.: 150, 300, 600)
    #[arg(long)]
    dpi: Option<u32>,

    /// Executa sem abrir janela gráfica (útil para automação/testes)
    #[arg(long)]
    headless: bool,

    /// Desativa a abertura automática da pasta ao concluir
    #[arg(long)]
    no_open_folder: bool,

    /// Arquivos PDF de entrada
    files: Vec<PathBuf>,
}

fn main() {
    let cli = Cli::parse();
    let mut config = AppConfig::load();

    if let Some(ref fmt_str) = cli.format {
        if let Some(fmt) = OutputFormat::from_str_opt(fmt_str) {
            config.format = fmt;
        }
    }
    if let Some(dpi_val) = cli.dpi {
        config.dpi = DpiPreset::from_u32_opt(dpi_val);
    }
    if cli.no_open_folder {
        config.open_folder_on_finish = false;
    }

    // Headless mode (CLI / automated testing)
    if cli.headless && (cli.export_pages || cli.extract_images) {
        let pdf_files: Vec<PathBuf> = cli.files.into_iter().filter(|p| p.exists()).collect();
        let cancel = Arc::new(AtomicBool::new(false));
        if cli.export_pages {
            let opts = ExportOptions {
                format: config.format,
                dpi: config.dpi,
                quality: config.jpg_quality,
            };
            match export_pdfs(&pdf_files, &opts, &cancel, |_| {}) {
                Ok(s) => {
                    println!(
                        "OK: {} pages exported -> {:?}",
                        s.pages_exported, s.output_dirs
                    );
                }
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    std::process::exit(1);
                }
            }
        } else if cli.extract_images {
            let opts = ExtractOptions {
                format: config.format,
                quality: config.jpg_quality,
                deduplicate: config.deduplicate_images,
            };
            match extract_images_from_pdfs(&pdf_paths_or_exit(pdf_files), &opts, &cancel, |_| {}) {
                Ok(s) => {
                    println!(
                        "OK: {} images extracted ({} duplicates skipped) -> {:?}",
                        s.images_extracted, s.duplicates_skipped, s.output_dirs
                    );
                }
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    std::process::exit(1);
                }
            }
        }
        return;
    }

    // Shell context-menu mode with compact floating progress window
    if (cli.export_pages || cli.extract_images) && !cli.files.is_empty() {
        let action = if cli.export_pages {
            ShellAction::ExportPages
        } else {
            ShellAction::ExtractImages
        };

        let mut viewport = egui::ViewportBuilder::default()
            .with_title(window_title(None))
            .with_inner_size([480.0, 165.0])
            .with_resizable(false)
            .with_maximize_button(false);
        if let Some(icon) = load_app_icon() {
            viewport = viewport.with_icon(Arc::new(icon));
        }

        let native_options = eframe::NativeOptions {
            viewport,
            centered: true,
            persist_window: false,
            ..Default::default()
        };

        let input_files = cli.files;
        let _ = eframe::run_native(
            "pdf2img_progress",
            native_options,
            Box::new(move |cc| {
                Ok(Box::new(ShellProgressApp::new(
                    cc,
                    action,
                    input_files,
                    config,
                )))
            }),
        );
        return;
    }

    // Minimalist resizable PDF viewer mode
    let initial_pdf = cli.files.into_iter().find(|p| p.exists());
    let initial_title = window_title(
        initial_pdf
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy())
            .as_deref(),
    );

    let mut viewport = egui::ViewportBuilder::default()
        .with_title(initial_title)
        .with_inner_size([980.0, 820.0])
        .with_min_inner_size([540.0, 420.0])
        .with_resizable(true)
        .with_drag_and_drop(true);
    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    let _ = eframe::run_native(
        "pdf2img_viewer",
        native_options,
        Box::new(move |cc| Ok(Box::new(Pdf2ImgApp::new(cc, initial_pdf, config)))),
    );
}

fn pdf_paths_or_exit(files: Vec<PathBuf>) -> Vec<PathBuf> {
    if files.is_empty() {
        eprintln!("ERROR: nenhum arquivo PDF encontrado.");
        std::process::exit(1);
    }
    files
}
