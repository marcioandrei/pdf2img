use crate::config::AppConfig;
use crate::constants::COPYRIGHT_SHORT;
use crate::exporter::{export_pdfs, ExportOptions};
use crate::extractor::{extract_images_from_pdfs, ExtractOptions};
use crate::ui_common::{apply_minimalist_style, apply_win32_taskbar_icon, open_in_explorer};
use crossbeam_channel::{unbounded, Receiver};
use egui::{Align, Color32, Layout, RichText};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy)]
pub enum ShellAction {
    ExportPages,
    ExtractImages,
}

enum ProgressMsg {
    Update {
        fraction: f32,
        headline: String,
        detail: String,
    },
    Done {
        summary: String,
        output_dirs: Vec<PathBuf>,
        is_error: bool,
        cancelled: bool,
    },
}

pub struct ShellProgressApp {
    rx: Receiver<ProgressMsg>,
    cancel: Arc<AtomicBool>,
    fraction: f32,
    headline: String,
    detail: String,
    finished: Option<(String, Vec<PathBuf>, bool, bool, Instant)>,
}

impl ShellProgressApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        action: ShellAction,
        pdf_paths: Vec<PathBuf>,
        config: AppConfig,
    ) -> Self {
        apply_minimalist_style(&cc.egui_ctx);
        apply_win32_taskbar_icon(cc);

        let (tx, rx) = unbounded::<ProgressMsg>();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_bg = Arc::clone(&cancel);
        let ctx_bg = cc.egui_ctx.clone();

        let initial_headline = match action {
            ShellAction::ExportPages => {
                format!("Exportando páginas para {}...", config.format.label())
            }
            ShellAction::ExtractImages => {
                format!("Extraindo imagens para {}...", config.format.label())
            }
        };

        thread::spawn(move || {
            let open_folder = config.open_folder_on_finish;
            match action {
                ShellAction::ExportPages => {
                    let opts = ExportOptions {
                        format: config.format,
                        dpi: config.dpi,
                        quality: config.jpg_quality,
                    };
                    let res = export_pdfs(&pdf_paths, &opts, &cancel_bg, |p| {
                        let file_base = if p.total_files > 1 {
                            (p.file_index.saturating_sub(1)) as f32 / p.total_files as f32
                        } else {
                            0.0
                        };
                        let page_frac = if p.total_pages > 0 {
                            p.current_page as f32 / p.total_pages as f32
                        } else {
                            0.0
                        };
                        let fraction = file_base + page_frac / (p.total_files.max(1) as f32);
                        let detail = if p.total_files > 1 {
                            format!(
                                "[{}/{}] {} — Página {} de {}",
                                p.file_index, p.total_files, p.current_file, p.current_page, p.total_pages
                            )
                        } else {
                            format!(
                                "{} — Página {} de {}",
                                p.current_file, p.current_page, p.total_pages
                            )
                        };
                        let _ = tx.send(ProgressMsg::Update {
                            fraction,
                            headline: format!(
                                "Exportando páginas em {} ({})...",
                                opts.format.label(),
                                opts.dpi.label()
                            ),
                            detail,
                        });
                        ctx_bg.request_repaint();
                    });

                    match res {
                        Ok(s) => {
                            if open_folder && !s.cancelled {
                                if let Some(first_dir) = s.output_dirs.first() {
                                    open_in_explorer(first_dir);
                                }
                            }
                            let msg = if s.cancelled {
                                format!("Cancelado ({} página(s) salva(s)).", s.pages_exported)
                            } else {
                                format!(
                                    "Concluído: {} página(s) exportada(s) em {}.",
                                    s.pages_exported,
                                    opts.format.label()
                                )
                            };
                            let _ = tx.send(ProgressMsg::Done {
                                summary: msg,
                                output_dirs: s.output_dirs,
                                is_error: false,
                                cancelled: s.cancelled,
                            });
                        }
                        Err(e) => {
                            crate::pdf_engine::log_diagnostic(&format!("Shell export error: {e}"));
                            let _ = tx.send(ProgressMsg::Done {
                                summary: format!("Erro: {e}"),
                                output_dirs: Vec::new(),
                                is_error: true,
                                cancelled: false,
                            });
                        }
                    }
                }
                ShellAction::ExtractImages => {
                    let opts = ExtractOptions {
                        format: config.format,
                        quality: config.jpg_quality,
                        deduplicate: config.deduplicate_images,
                    };
                    let fmt_label = opts.format.label();
                    let res = extract_images_from_pdfs(&pdf_paths, &opts, &cancel_bg, |p| {
                        let file_base = if p.total_files > 1 {
                            (p.file_index.saturating_sub(1)) as f32 / p.total_files as f32
                        } else {
                            0.0
                        };
                        let page_frac = if p.total_pages > 0 {
                            p.current_page as f32 / p.total_pages as f32
                        } else {
                            0.0
                        };
                        let fraction = file_base + page_frac / (p.total_files.max(1) as f32);
                        let detail = if p.total_files > 1 {
                            format!(
                                "[{}/{}] {} — Pág. {}/{} ({} imagem(ns))",
                                p.file_index,
                                p.total_files,
                                p.current_file,
                                p.current_page,
                                p.total_pages,
                                p.images_extracted
                            )
                        } else {
                            format!(
                                "{} — Página {} de {} ({} imagem(ns))",
                                p.current_file, p.current_page, p.total_pages, p.images_extracted
                            )
                        };
                        let _ = tx.send(ProgressMsg::Update {
                            fraction,
                            headline: format!(
                                "Extraindo imagens em {fmt_label} (resolução nativa)..."
                            ),
                            detail,
                        });
                        ctx_bg.request_repaint();
                    });

                    match res {
                        Ok(s) => {
                            if open_folder && !s.cancelled && s.images_extracted > 0 {
                                if let Some(first_dir) = s.output_dirs.first() {
                                    open_in_explorer(first_dir);
                                }
                            }
                            let msg = if s.cancelled {
                                format!(
                                    "Cancelado ({} imagem(ns) salva(s)).",
                                    s.images_extracted
                                )
                            } else if s.images_extracted == 0 {
                                "Nenhuma imagem embutida encontrada.".to_string()
                            } else {
                                let dup = if s.duplicates_skipped > 0 {
                                    format!(" ({} duplicada(s) ignorada(s))", s.duplicates_skipped)
                                } else {
                                    String::new()
                                };
                                format!(
                                    "Concluído: {} imagem(ns) extraída(s) em {fmt_label}{dup}.",
                                    s.images_extracted
                                )
                            };
                            let _ = tx.send(ProgressMsg::Done {
                                summary: msg,
                                output_dirs: s.output_dirs,
                                is_error: false,
                                cancelled: s.cancelled,
                            });
                        }
                        Err(e) => {
                            crate::pdf_engine::log_diagnostic(&format!("Shell export error: {e}"));
                            let _ = tx.send(ProgressMsg::Done {
                                summary: format!("Erro: {e}"),
                                output_dirs: Vec::new(),
                                is_error: true,
                                cancelled: false,
                            });
                        }
                    }
                }
            }
            ctx_bg.request_repaint();
        });

        Self {
            rx,
            cancel,
            fraction: 0.0,
            headline: initial_headline,
            detail: "Preparando...".to_string(),
            finished: None,
        }
    }
}

impl eframe::App for ShellProgressApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                ProgressMsg::Update {
                    fraction,
                    headline,
                    detail,
                } => {
                    self.fraction = fraction.clamp(0.0, 1.0);
                    self.headline = headline;
                    self.detail = detail;
                }
                ProgressMsg::Done {
                    summary,
                    output_dirs,
                    is_error,
                    cancelled,
                } => {
                    self.fraction = 1.0;
                    self.finished = Some((summary, output_dirs, is_error, cancelled, Instant::now()));
                }
            }
        }

        // Auto-close smoothly after 2.2s on clean completion (stays open on errors so user reads it)
        if let Some((_, _, is_error, _, finished_at)) = &self.finished {
            if !is_error {
                if finished_at.elapsed() >= Duration::from_millis(2200) {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                }
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(24, 27, 34))
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    if let Some((ref summary, ref dirs, is_error, _, _)) = self.finished {
                        let color = if is_error {
                            Color32::from_rgb(248, 113, 113)
                        } else {
                            Color32::from_rgb(74, 222, 128)
                        };
                        ui.label(RichText::new(summary).size(15.0).strong().color(color));
                        ui.add_space(10.0);
                        ui.add(
                            egui::ProgressBar::new(1.0)
                                .desired_width(ui.available_width()),
                        );
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(COPYRIGHT_SHORT)
                                    .small()
                                    .color(Color32::from_rgb(120, 130, 148)),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Fechar").clicked() {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                                if let Some(first_dir) = dirs.first() {
                                    if ui.button("Abrir pasta").clicked() {
                                        open_in_explorer(first_dir);
                                    }
                                }
                            });
                        });
                    } else {
                        ui.label(
                            RichText::new(&self.headline)
                                .size(15.0)
                                .strong()
                                .color(Color32::from_rgb(241, 245, 249)),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(&self.detail)
                                .small()
                                .color(Color32::from_rgb(156, 163, 175)),
                        );
                        ui.add_space(10.0);
                        ui.add(
                            egui::ProgressBar::new(self.fraction)
                                .desired_width(ui.available_width())
                                .show_percentage(),
                        );
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(COPYRIGHT_SHORT)
                                    .small()
                                    .color(Color32::from_rgb(120, 130, 148)),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("Cancelar").clicked() {
                                    self.cancel.store(true, Ordering::Relaxed);
                                }
                            });
                        });
                    }
                });
            });
    }
}
