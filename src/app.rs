use crate::config::{AppConfig, DpiPreset, OutputFormat};
use crate::constants::{window_title, APP_NAME, APP_VERSION, COPYRIGHT_FULL, COPYRIGHT_SHORT};
use crate::exporter::{export_document_pages, ExportOptions};
use crate::extractor::{extract_images_from_document, ExtractOptions};
use crate::pdf_engine::{
    init_pdfium, log_diagnostic, render_page_rgba, to_windows_safe_path, PageSizePt,
};
use crate::ui_common::{
    apply_minimalist_style, apply_win32_taskbar_icon, load_app_icon_texture, open_in_explorer,
};
use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::{
    Align, Color32, ColorImage, CornerRadius, Key, Layout, Modifiers, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, TextureHandle, TextureOptions, Vec2,
};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

enum WorkerCommand {
    Open {
        path: PathBuf,
    },
    RenderPage {
        page_index: usize,
        target_w: u32,
        target_h: u32,
        request_id: u64,
    },
    ExportPages {
        options: ExportOptions,
        open_folder: bool,
        cancel: Arc<AtomicBool>,
        task_tx: Sender<TaskEvent>,
    },
    ExtractImages {
        options: ExtractOptions,
        open_folder: bool,
        cancel: Arc<AtomicBool>,
        task_tx: Sender<TaskEvent>,
    },
}

enum RenderEvent {
    Opened {
        path: PathBuf,
        page_count: usize,
        page_sizes: Vec<PageSizePt>,
    },
    PageRendered {
        page_index: usize,
        width: u32,
        height: u32,
        rgba: Vec<u8>,
        request_id: u64,
    },
    Error {
        message: String,
    },
}

enum TaskEvent {
    Progress {
        fraction: f32,
        label: String,
    },
    Finished {
        message: String,
        output_dir: Option<PathBuf>,
        is_error: bool,
    },
}

struct ActiveTask {
    rx: Receiver<TaskEvent>,
    cancel: Arc<AtomicBool>,
    fraction: f32,
    label: String,
}

#[derive(Clone, Copy, PartialEq)]
enum ZoomMode {
    FitPage,
    Manual(f32),
}

pub struct Pdf2ImgApp {
    config: AppConfig,
    worker_tx: Sender<WorkerCommand>,
    render_rx: Receiver<RenderEvent>,
    next_request_id: u64,

    // Document state
    current_path: Option<PathBuf>,
    page_count: usize,
    page_sizes: Vec<PageSizePt>,
    current_page: usize,
    page_input: String,

    // Texture & dynamic resize state
    page_texture: Option<TextureHandle>,
    rendered_page_index: Option<usize>,
    rendered_px_size: (u32, u32),
    last_desired_px: (u32, u32),
    resize_debounce_at: Option<Instant>,
    is_rendering: bool,
    zoom_mode: ZoomMode,
    last_scroll_flip: Instant,

    // UI dialogs & feedback
    app_icon_tex: Option<TextureHandle>,
    show_settings: bool,
    active_task: Option<ActiveTask>,
    status_message: Option<(String, bool, Option<PathBuf>)>,
    last_title: String,
}

impl Pdf2ImgApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        initial_pdf: Option<PathBuf>,
        config: AppConfig,
    ) -> Self {
        apply_minimalist_style(&cc.egui_ctx);
        apply_win32_taskbar_icon(cc);
        let app_icon_tex = load_app_icon_texture(&cc.egui_ctx);

        let (cmd_tx, cmd_rx) = unbounded::<WorkerCommand>();
        let (evt_tx, evt_rx) = unbounded::<RenderEvent>();
        let ctx_clone = cc.egui_ctx.clone();

        thread::spawn(move || {
            pdfium_worker_loop(cmd_rx, evt_tx, ctx_clone);
        });

        let mut app = Self {
            config,
            worker_tx: cmd_tx,
            render_rx: evt_rx,
            next_request_id: 1,
            current_path: None,
            page_count: 0,
            page_sizes: Vec::new(),
            current_page: 0,
            page_input: String::new(),
            page_texture: None,
            rendered_page_index: None,
            rendered_px_size: (0, 0),
            last_desired_px: (0, 0),
            resize_debounce_at: None,
            is_rendering: false,
            zoom_mode: ZoomMode::FitPage,
            last_scroll_flip: Instant::now() - Duration::from_secs(1),
            app_icon_tex,
            show_settings: false,
            active_task: None,
            status_message: None,
            last_title: window_title(None),
        };

        if let Some(path) = initial_pdf {
            app.open_pdf(path, &cc.egui_ctx);
        }

        app
    }

    fn alloc_request_id(&mut self) -> u64 {
        self.next_request_id += 1;
        self.next_request_id
    }

    fn open_pdf(&mut self, path: PathBuf, ctx: &egui::Context) {
        if let Some(ref task) = self.active_task {
            task.cancel.store(true, Ordering::Relaxed);
        }
        self.status_message = None;
        self.is_rendering = true;
        self.zoom_mode = ZoomMode::FitPage;
        self.page_texture = None;
        self.rendered_page_index = None;
        self.rendered_px_size = (0, 0);
        self.last_desired_px = (0, 0);

        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned());
        self.update_window_title(ctx, file_name.as_deref());

        let _ = self.worker_tx.send(WorkerCommand::Open { path });
    }

    fn update_window_title(&mut self, ctx: &egui::Context, file_name: Option<&str>) {
        let title = window_title(file_name);
        if title != self.last_title {
            self.last_title = title.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        }
    }

    fn open_file_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Abrir arquivo PDF")
            .add_filter("Documentos PDF", &["pdf"])
            .pick_file()
        {
            self.open_pdf(path, ctx);
        }
    }

    fn go_to_page(&mut self, new_page: usize) {
        if self.page_count == 0 {
            return;
        }
        let clamped = new_page.min(self.page_count - 1);
        if clamped != self.current_page {
            self.current_page = clamped;
            self.page_input = (self.current_page + 1).to_string();
            self.rendered_px_size = (0, 0);
            self.resize_debounce_at = None;
        }
    }

    fn request_render_current_page(&mut self, target_w: u32, target_h: u32) {
        if self.page_count == 0 || self.active_task.is_some() {
            return;
        }
        let req_id = self.alloc_request_id();
        self.is_rendering = true;
        self.last_desired_px = (target_w, target_h);
        let _ = self.worker_tx.send(WorkerCommand::RenderPage {
            page_index: self.current_page,
            target_w,
            target_h,
            request_id: req_id,
        });
    }

    fn start_export_pages(&mut self) {
        if self.current_path.is_none() || self.active_task.is_some() {
            return;
        }

        let (tx, rx) = unbounded::<TaskEvent>();
        let cancel = Arc::new(AtomicBool::new(false));
        let options = ExportOptions {
            format: self.config.format,
            dpi: self.config.dpi,
            quality: self.config.jpg_quality,
        };
        let fmt_label = options.format.label();

        self.status_message = None;
        self.active_task = Some(ActiveTask {
            rx,
            cancel: Arc::clone(&cancel),
            fraction: 0.0,
            label: format!("Exportando páginas em {fmt_label}..."),
        });

        let _ = self.worker_tx.send(WorkerCommand::ExportPages {
            options,
            open_folder: self.config.open_folder_on_finish,
            cancel,
            task_tx: tx,
        });
    }

    fn start_extract_images(&mut self) {
        if self.current_path.is_none() || self.active_task.is_some() {
            return;
        }

        let (tx, rx) = unbounded::<TaskEvent>();
        let cancel = Arc::new(AtomicBool::new(false));
        let options = ExtractOptions {
            format: self.config.format,
            quality: self.config.jpg_quality,
            deduplicate: self.config.deduplicate_images,
        };
        let fmt_label = options.format.label();

        self.status_message = None;
        self.active_task = Some(ActiveTask {
            rx,
            cancel: Arc::clone(&cancel),
            fraction: 0.0,
            label: format!("Extraindo imagens em {fmt_label}..."),
        });

        let _ = self.worker_tx.send(WorkerCommand::ExtractImages {
            options,
            open_folder: self.config.open_folder_on_finish,
            cancel,
            task_tx: tx,
        });
    }

    fn poll_events(&mut self, ctx: &egui::Context) {
        while let Ok(evt) = self.render_rx.try_recv() {
            match evt {
                RenderEvent::Opened {
                    path,
                    page_count,
                    page_sizes,
                } => {
                    self.current_path = Some(path.clone());
                    self.page_count = page_count;
                    self.page_sizes = page_sizes;
                    self.current_page = 0;
                    self.page_input = if page_count > 0 {
                        "1".to_string()
                    } else {
                        String::new()
                    };
                    self.rendered_page_index = None;
                    self.rendered_px_size = (0, 0);
                    self.is_rendering = false;

                    let file_name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned());
                    self.update_window_title(ctx, file_name.as_deref());
                }
                RenderEvent::PageRendered {
                    page_index,
                    width,
                    height,
                    rgba,
                    request_id,
                } => {
                    if page_index == self.current_page {
                        let color_image = ColorImage::from_rgba_unmultiplied(
                            [width as usize, height as usize],
                            &rgba,
                        );
                        let tex = ctx.load_texture(
                            "pdf_page_tex",
                            color_image,
                            TextureOptions::LINEAR,
                        );
                        self.page_texture = Some(tex);
                        self.rendered_page_index = Some(page_index);
                        self.rendered_px_size = (width, height);
                    }
                    if request_id >= self.next_request_id {
                        self.is_rendering = false;
                    }
                }
                RenderEvent::Error { message } => {
                    self.is_rendering = false;
                    self.status_message = Some((message, true, None));
                }
            }
        }

        let mut finished: Option<(String, bool, Option<PathBuf>)> = None;
        if let Some(ref mut task) = self.active_task {
            while let Ok(evt) = task.rx.try_recv() {
                match evt {
                    TaskEvent::Progress { fraction, label } => {
                        task.fraction = fraction;
                        task.label = label;
                    }
                    TaskEvent::Finished {
                        message,
                        output_dir,
                        is_error,
                    } => {
                        finished = Some((message, is_error, output_dir));
                    }
                }
            }
        }
        if let Some(done) = finished {
            self.active_task = None;
            self.status_message = Some(done);
        }
    }

    fn handle_shortcuts_and_drop(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if let Some(pdf) = dropped.into_iter().find(|p| {
            p.extension()
                .map(|e| e.eq_ignore_ascii_case("pdf"))
                .unwrap_or(false)
        }) {
            self.open_pdf(pdf, ctx);
        }

        let text_editing = ctx.wants_keyboard_input();

        let open_pressed = ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::O));
        if open_pressed {
            self.open_file_dialog(ctx);
        }

        let export_pressed = ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::E));
        if export_pressed {
            self.start_export_pages();
        }

        let extract_pressed = ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::I));
        if extract_pressed {
            self.start_extract_images();
        }

        if !text_editing && self.page_count > 0 {
            let (prev, next, first, last, fit_reset, zoom_in, zoom_out) = ctx.input(|i| {
                let prev = i.key_pressed(Key::ArrowLeft)
                    || i.key_pressed(Key::PageUp)
                    || (self.zoom_mode == ZoomMode::FitPage && i.key_pressed(Key::ArrowUp));
                let next = i.key_pressed(Key::ArrowRight)
                    || i.key_pressed(Key::PageDown)
                    || (self.zoom_mode == ZoomMode::FitPage && i.key_pressed(Key::ArrowDown));
                let first = i.key_pressed(Key::Home);
                let last = i.key_pressed(Key::End);
                let fit_reset = i.key_pressed(Key::Num0);
                let zoom_in =
                    i.modifiers.command && (i.key_pressed(Key::Plus) || i.key_pressed(Key::Equals));
                let zoom_out = i.modifiers.command && i.key_pressed(Key::Minus);
                (prev, next, first, last, fit_reset, zoom_in, zoom_out)
            });

            if prev && self.current_page > 0 {
                self.go_to_page(self.current_page - 1);
            } else if next && self.current_page + 1 < self.page_count {
                self.go_to_page(self.current_page + 1);
            } else if first {
                self.go_to_page(0);
            } else if last {
                self.go_to_page(self.page_count - 1);
            }

            if fit_reset {
                self.zoom_mode = ZoomMode::FitPage;
                self.rendered_px_size = (0, 0);
            } else if zoom_in {
                let cur = match self.zoom_mode {
                    ZoomMode::FitPage => 1.25,
                    ZoomMode::Manual(z) => (z * 1.25).min(4.0),
                };
                self.zoom_mode = ZoomMode::Manual(cur);
            } else if zoom_out {
                let cur = match self.zoom_mode {
                    ZoomMode::FitPage => 0.8,
                    ZoomMode::Manual(z) => (z / 1.25).max(0.25),
                };
                self.zoom_mode = ZoomMode::Manual(cur);
            }
        }
    }

    fn draw_top_bar(&mut self, ctx: &egui::Context) {
        let has_doc = self.page_count > 0;
        let busy = self.active_task.is_some();

        egui::TopBottomPanel::top("toolbar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(28, 32, 41))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 51, 65))),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if let Some(ref icon_tex) = self.app_icon_tex {
                        ui.add(
                            egui::Image::new((icon_tex.id(), Vec2::splat(24.0)))
                                .corner_radius(CornerRadius::same(5)),
                        )
                        .on_hover_text("pdf2img — Márcio Guimarães");
                    }

                    if ui
                        .button("Abrir PDF")
                        .on_hover_text("Abrir arquivo PDF (Ctrl+O)")
                        .clicked()
                    {
                        self.open_file_dialog(ctx);
                    }

                    ui.separator();

                    ui.add_enabled_ui(has_doc, |ui| {
                        if ui
                            .add_enabled(self.current_page > 0, egui::Button::new("◀"))
                            .on_hover_text("Página anterior (← / PgUp)")
                            .clicked()
                        {
                            self.go_to_page(self.current_page.saturating_sub(1));
                        }

                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.page_input)
                                .desired_width(44.0)
                                .horizontal_align(Align::Center),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            if let Ok(p) = self.page_input.trim().parse::<usize>() {
                                if p >= 1 && p <= self.page_count {
                                    self.go_to_page(p - 1);
                                }
                            }
                            self.page_input = (self.current_page + 1).to_string();
                        }

                        ui.label(
                            RichText::new(format!("/ {}", self.page_count))
                                .color(Color32::from_rgb(156, 163, 175)),
                        );

                        if ui
                            .add_enabled(
                                self.current_page + 1 < self.page_count,
                                egui::Button::new("▶"),
                            )
                            .on_hover_text("Próxima página (→ / PgDn)")
                            .clicked()
                        {
                            self.go_to_page(self.current_page + 1);
                        }
                    });

                    ui.separator();

                    let prev_fmt = self.config.format;
                    egui::ComboBox::from_id_salt("fmt_combo")
                        .width(64.0)
                        .selected_text(self.config.format.label())
                        .show_ui(ui, |ui| {
                            for fmt in OutputFormat::ALL {
                                ui.selectable_value(&mut self.config.format, fmt, fmt.label());
                            }
                        });
                    if self.config.format != prev_fmt {
                        self.config.save();
                    }

                    let prev_dpi = self.config.dpi;
                    egui::ComboBox::from_id_salt("dpi_combo")
                        .width(96.0)
                        .selected_text(self.config.dpi.label())
                        .show_ui(ui, |ui| {
                            for dpi in DpiPreset::ALL {
                                ui.selectable_value(&mut self.config.dpi, dpi, dpi.label());
                            }
                        });
                    if self.config.dpi != prev_dpi {
                        self.config.save();
                    }

                    ui.separator();

                    let export_btn = egui::Button::new(
                        RichText::new("Exportar Páginas").color(Color32::WHITE).strong(),
                    )
                    .fill(if has_doc && !busy {
                        Color32::from_rgb(2, 132, 199)
                    } else {
                        Color32::from_rgb(45, 55, 72)
                    });
                    if ui
                        .add_enabled(has_doc && !busy, export_btn)
                        .on_hover_text(
                            "Converte todas as páginas na resolução selecionada para pasta com mesmo nome do PDF (Ctrl+E)",
                        )
                        .clicked()
                    {
                        self.start_export_pages();
                    }

                    let extract_btn = egui::Button::new(
                        RichText::new("Extrair Imagens").color(Color32::WHITE).strong(),
                    )
                    .fill(if has_doc && !busy {
                        Color32::from_rgb(13, 148, 136)
                    } else {
                        Color32::from_rgb(45, 55, 72)
                    });
                    if ui
                        .add_enabled(has_doc && !busy, extract_btn)
                        .on_hover_text(
                            "Extrai todas as imagens embutidas do PDF no formato selecionado (JPG / PNG / JPX) na resolução nativa máxima (Ctrl+I)",
                        )
                        .clicked()
                    {
                        self.start_extract_images();
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let gear = ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Opções").color(Color32::from_rgb(236, 241, 248)),
                                )
                                .selected(self.show_settings),
                            )
                            .on_hover_text("Preferências e Sobre o pdf2img");
                        if gear.clicked() {
                            self.show_settings = !self.show_settings;
                        }
                    });
                });
            });
    }

    fn draw_settings_window(&mut self, ctx: &egui::Context) {
        if !self.show_settings {
            return;
        }
        let mut open = self.show_settings;
        egui::Window::new("Opções — pdf2img")
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-12.0, 52.0))
            .show(ctx, |ui| {
                let mut changed = false;

                ui.label(RichText::new("Exportação e Extração").strong());
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    ui.label("Qualidade JPG/JPX:");
                    if ui
                        .add(
                            egui::Slider::new(&mut self.config.jpg_quality, 80..=100)
                                .suffix("%"),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });

                if ui
                    .checkbox(
                        &mut self.config.deduplicate_images,
                        "Evitar imagens duplicadas na extração",
                    )
                    .changed()
                {
                    changed = true;
                }

                if ui
                    .checkbox(
                        &mut self.config.open_folder_on_finish,
                        "Abrir pasta de destino ao concluir",
                    )
                    .changed()
                {
                    changed = true;
                }

                if changed {
                    self.config.save();
                }

                ui.separator();
                ui.label(RichText::new(format!("{APP_NAME} v{APP_VERSION}")).strong());
                ui.label(
                    RichText::new(COPYRIGHT_FULL)
                        .small()
                        .color(Color32::from_rgb(156, 163, 175)),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(
                        "Atalhos: Ctrl+O Abrir • Ctrl+E Exportar • Ctrl+I Extrair • Ctrl+Scroll Zoom • 0 Ajustar à página",
                    )
                    .small()
                    .color(Color32::from_rgb(130, 140, 158)),
                );
            });
        self.show_settings = open;
    }

    fn draw_bottom_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(24, 27, 34))
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 51, 65))),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(ref task) = self.active_task {
                        ui.add(
                            egui::ProgressBar::new(task.fraction)
                                .desired_width(180.0)
                                .show_percentage(),
                        );
                        ui.label(RichText::new(&task.label).small());
                        if ui.small_button("Cancelar").clicked() {
                            task.cancel.store(true, Ordering::Relaxed);
                        }
                    } else if let Some((ref msg, is_err, ref out_dir)) = self.status_message {
                        let color = if is_err {
                            Color32::from_rgb(248, 113, 113)
                        } else {
                            Color32::from_rgb(74, 222, 128)
                        };
                        ui.label(RichText::new(msg).small().strong().color(color));
                        if let Some(dir) = out_dir {
                            if ui.small_button("Abrir pasta").clicked() {
                                open_in_explorer(dir);
                            }
                        }
                    } else if let Some(size_pt) = self.page_sizes.get(self.current_page) {
                        let zoom_str = match self.zoom_mode {
                            ZoomMode::FitPage => "Ajustado à página".to_string(),
                            ZoomMode::Manual(z) => format!("Zoom {:.0}%", z * 100.0),
                        };
                        ui.label(
                            RichText::new(format!(
                                "{:.0} × {:.0} mm  •  {}",
                                size_pt.width_mm(),
                                size_pt.height_mm(),
                                zoom_str
                            ))
                            .small()
                            .color(Color32::from_rgb(156, 163, 175)),
                        );
                        if matches!(self.zoom_mode, ZoomMode::Manual(_)) {
                            if ui.small_button("Ajustar à página").clicked() {
                                self.zoom_mode = ZoomMode::FitPage;
                                self.rendered_px_size = (0, 0);
                            }
                        }
                    } else {
                        ui.label(
                            RichText::new(
                                "Pronto — arraste um PDF para a janela ou clique em Abrir PDF",
                            )
                            .small()
                            .color(Color32::from_rgb(148, 163, 184)),
                        );
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(COPYRIGHT_SHORT)
                                .small()
                                .color(Color32::from_rgb(120, 130, 148)),
                        );
                    });
                });
            });
    }

    fn draw_canvas(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(18, 20, 26))
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ctx, |ui| {
                let avail = ui.available_size();

                if self.page_count == 0 {
                    ui.centered_and_justified(|ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space((avail.y * 0.20).max(16.0));
                            if let Some(ref icon_tex) = self.app_icon_tex {
                                ui.add(
                                    egui::Image::new((icon_tex.id(), Vec2::splat(76.0)))
                                        .corner_radius(CornerRadius::same(16)),
                                );
                                ui.add_space(10.0);
                            }
                            ui.label(
                                RichText::new("pdf2img")
                                    .size(32.0)
                                    .strong()
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "Arraste um arquivo PDF aqui ou clique abaixo para abrir",
                                )
                                .size(15.0)
                                .color(Color32::from_rgb(148, 163, 184)),
                            );
                            ui.add_space(18.0);
                            let btn = egui::Button::new(
                                RichText::new("Abrir arquivo PDF...")
                                    .size(15.0)
                                    .color(Color32::WHITE)
                                    .strong(),
                            )
                            .fill(Color32::from_rgb(2, 132, 199))
                            .min_size(Vec2::new(190.0, 38.0));
                            if ui.add(btn).clicked() {
                                self.open_file_dialog(ctx);
                            }
                            ui.add_space(20.0);
                            ui.label(
                                RichText::new(
                                    "Visualização rápida • Exportação de páginas (JPG / PNG / JPX) • Extração de imagens nativas",
                                )
                                .small()
                                .color(Color32::from_rgb(100, 116, 139)),
                            );
                        });
                    });
                    return;
                }

                let size_pt = self
                    .page_sizes
                    .get(self.current_page)
                    .copied()
                    .unwrap_or(PageSizePt {
                        width_pt: 595.0,
                        height_pt: 842.0,
                    });

                let aspect = (size_pt.width_pt / size_pt.height_pt.max(1.0)).max(0.05);

                let fit_w = avail.x.max(64.0);
                let fit_h = avail.y.max(64.0);
                let (base_w, base_h) = if fit_w / fit_h > aspect {
                    (fit_h * aspect, fit_h)
                } else {
                    (fit_w, fit_w / aspect)
                };

                let (display_w, display_h) = match self.zoom_mode {
                    ZoomMode::FitPage => (base_w, base_h),
                    ZoomMode::Manual(z) => (base_w * z, base_h * z),
                };

                let (scroll_delta, ctrl_down) =
                    ctx.input(|i| (i.smooth_scroll_delta.y, i.modifiers.command));
                if scroll_delta.abs() > 1.0 && ui.rect_contains_pointer(ui.max_rect()) {
                    if ctrl_down {
                        let factor = if scroll_delta > 0.0 { 1.12 } else { 1.0 / 1.12 };
                        let cur = match self.zoom_mode {
                            ZoomMode::FitPage => 1.0,
                            ZoomMode::Manual(z) => z,
                        };
                        let next_z = (cur * factor).clamp(0.25, 4.0);
                        if (next_z - 1.0).abs() < 0.04 {
                            self.zoom_mode = ZoomMode::FitPage;
                        } else {
                            self.zoom_mode = ZoomMode::Manual(next_z);
                        }
                    } else if self.zoom_mode == ZoomMode::FitPage
                        && self.last_scroll_flip.elapsed() > Duration::from_millis(160)
                    {
                        if scroll_delta < -12.0 && self.current_page + 1 < self.page_count {
                            self.go_to_page(self.current_page + 1);
                            self.last_scroll_flip = Instant::now();
                        } else if scroll_delta > 12.0 && self.current_page > 0 {
                            self.go_to_page(self.current_page - 1);
                            self.last_scroll_flip = Instant::now();
                        }
                    }
                }

                let ppp = ctx.pixels_per_point().max(1.0);
                let desired_w = (display_w * ppp).round().clamp(64.0, 4096.0) as u32;
                let desired_h = (display_h * ppp).round().clamp(64.0, 4096.0) as u32;

                let page_changed = self.rendered_page_index != Some(self.current_page);
                let size_diff = (desired_w as i32 - self.rendered_px_size.0 as i32)
                    .abs()
                    .max((desired_h as i32 - self.rendered_px_size.1 as i32).abs());

                if self.active_task.is_none() {
                    if page_changed {
                        self.resize_debounce_at = None;
                        if self.last_desired_px != (desired_w, desired_h) || !self.is_rendering {
                            self.request_render_current_page(desired_w, desired_h);
                        }
                    } else if size_diff > 18 {
                        if self.last_desired_px != (desired_w, desired_h) {
                            self.last_desired_px = (desired_w, desired_h);
                            self.resize_debounce_at = Some(Instant::now());
                        }
                        if let Some(t) = self.resize_debounce_at {
                            if t.elapsed() >= Duration::from_millis(110) {
                                self.resize_debounce_at = None;
                                self.request_render_current_page(desired_w, desired_h);
                            } else {
                                ctx.request_repaint_after(Duration::from_millis(50));
                            }
                        }
                    }
                }

                match self.zoom_mode {
                    ZoomMode::FitPage => {
                        let (rect, _) = ui.allocate_exact_size(avail, Sense::hover());
                        let page_size = Vec2::new(display_w, display_h);
                        let top_left = Pos2::new(
                            rect.center().x - page_size.x * 0.5,
                            rect.center().y - page_size.y * 0.5,
                        );
                        let page_rect = Rect::from_min_size(top_left, page_size);
                        self.paint_page_rect(ui, page_rect);
                    }
                    ZoomMode::Manual(_) => {
                        ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                            let content_w = display_w.max(avail.x);
                            let content_h = display_h.max(avail.y);
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::new(content_w, content_h),
                                Sense::hover(),
                            );
                            let page_size = Vec2::new(display_w, display_h);
                            let top_left = Pos2::new(
                                rect.center().x - page_size.x * 0.5,
                                rect.center().y - page_size.y * 0.5,
                            );
                            let page_rect = Rect::from_min_size(top_left, page_size);
                            self.paint_page_rect(ui, page_rect);
                        });
                    }
                }

                let hovering_file = ctx.input(|i| !i.raw.hovered_files.is_empty());
                if hovering_file {
                    let screen = ctx.screen_rect();
                    let painter = ctx.layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("drop_overlay"),
                    ));
                    painter.rect_filled(
                        screen,
                        0.0,
                        Color32::from_rgba_unmultiplied(15, 23, 42, 185),
                    );
                    painter.rect_stroke(
                        screen.shrink(20.0),
                        CornerRadius::same(12),
                        Stroke::new(2.5_f32, Color32::from_rgb(56, 189, 248)),
                        egui::StrokeKind::Inside,
                    );
                    painter.text(
                        screen.center(),
                        egui::Align2::CENTER_CENTER,
                        "Solte o arquivo PDF para abrir",
                        egui::FontId::proportional(24.0),
                        Color32::WHITE,
                    );
                }
            });
    }

    fn paint_page_rect(&self, ui: &mut egui::Ui, page_rect: Rect) {
        let painter = ui.painter();
        let shadow_rect = page_rect.translate(Vec2::new(0.0, 4.0)).expand(2.0);
        painter.rect_filled(
            shadow_rect,
            CornerRadius::same(3),
            Color32::from_rgba_unmultiplied(0, 0, 0, 90),
        );

        painter.rect_filled(page_rect, CornerRadius::same(2), Color32::WHITE);

        if let Some(ref tex) = self.page_texture {
            painter.image(
                tex.id(),
                page_rect,
                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            painter.text(
                page_rect.center(),
                egui::Align2::CENTER_CENTER,
                "Carregando página...",
                egui::FontId::proportional(16.0),
                Color32::from_rgb(100, 116, 139),
            );
        }
    }
}

impl eframe::App for Pdf2ImgApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_events(ctx);
        self.handle_shortcuts_and_drop(ctx);
        self.draw_top_bar(ctx);
        self.draw_bottom_bar(ctx);
        self.draw_canvas(ctx);
        self.draw_settings_window(ctx);
    }
}

/// Single dedicated Pdfium worker thread for the entire GUI process.
/// Ensures FPDF_InitLibrary() is called once, PDFium is never accessed from multiple threads,
/// and Export/Extract reuse the already-open document cleanly.
fn pdfium_worker_loop(
    rx: Receiver<WorkerCommand>,
    tx: Sender<RenderEvent>,
    ctx: egui::Context,
) {
    let pdfium = match init_pdfium() {
        Ok(p) => p,
        Err(e) => {
            log_diagnostic(&format!("Worker init_pdfium failed: {e}"));
            let _ = tx.send(RenderEvent::Error {
                message: e.to_string(),
            });
            ctx.request_repaint();
            return;
        }
    };

    let mut current_doc: Option<pdfium_render::prelude::PdfDocument<'_>> = None;
    let mut current_path: Option<PathBuf> = None;
    let mut queue: VecDeque<WorkerCommand> = VecDeque::new();

    loop {
        if queue.is_empty() {
            match rx.recv() {
                Ok(cmd) => queue.push_back(cmd),
                Err(_) => break,
            }
        }
        // Drain pending messages, coalescing ONLY consecutive RenderPage requests
        while let Ok(next_cmd) = rx.try_recv() {
            if matches!(next_cmd, WorkerCommand::RenderPage { .. })
                && matches!(queue.back(), Some(WorkerCommand::RenderPage { .. }))
            {
                queue.pop_back();
            }
            queue.push_back(next_cmd);
        }

        let Some(cmd) = queue.pop_front() else {
            continue;
        };

        match cmd {
            WorkerCommand::Open { path } => {
                current_doc = None;
                current_path = None;
                let safe_path = to_windows_safe_path(&path);
                match pdfium.load_pdf_from_file(&safe_path, None) {
                    Ok(doc) => {
                        // Fast metadata-only page size lookup (FPDF_GetPageSizeByIndexF)
                        // instead of loading every page of a huge PDF!
                        let page_sizes: Vec<PageSizePt> = match doc.pages().page_sizes() {
                            Ok(rects) => rects
                                .into_iter()
                                .map(|r| PageSizePt {
                                    width_pt: r.width().value,
                                    height_pt: r.height().value,
                                })
                                .collect(),
                            Err(_) => {
                                let count = doc.pages().len() as usize;
                                vec![
                                    PageSizePt {
                                        width_pt: 595.28,
                                        height_pt: 841.89,
                                    };
                                    count
                                ]
                            }
                        };
                        let page_count = page_sizes.len();
                        current_doc = Some(doc);
                        current_path = Some(path.clone());
                        let _ = tx.send(RenderEvent::Opened {
                            path,
                            page_count,
                            page_sizes,
                        });
                    }
                    Err(e) => {
                        let msg = format!("Não foi possível abrir o PDF: {e}");
                        log_diagnostic(&format!("Open failed ({}): {msg}", path.display()));
                        let _ = tx.send(RenderEvent::Error { message: msg });
                    }
                }
                ctx.request_repaint();
            }
            WorkerCommand::RenderPage {
                page_index,
                target_w,
                target_h,
                request_id,
            } => {
                if let Some(ref doc) = current_doc {
                    if let Ok(page) = doc.pages().get(page_index as u16) {
                        match render_page_rgba(&page, target_w, target_h) {
                            Ok(rendered) => {
                                let _ = tx.send(RenderEvent::PageRendered {
                                    page_index,
                                    width: rendered.width,
                                    height: rendered.height,
                                    rgba: rendered.rgba,
                                    request_id,
                                });
                            }
                            Err(e) => {
                                log_diagnostic(&format!("Render page {} failed: {e}", page_index + 1));
                                let _ = tx.send(RenderEvent::Error {
                                    message: e.to_string(),
                                });
                            }
                        }
                        ctx.request_repaint();
                    }
                }
            }
            WorkerCommand::ExportPages {
                options,
                open_folder,
                cancel,
                task_tx,
            } => {
                let (Some(ref doc), Some(ref pdf_path)) = (&current_doc, &current_path) else {
                    let _ = task_tx.send(TaskEvent::Finished {
                        message: "Nenhum PDF aberto para exportar.".to_string(),
                        output_dir: None,
                        is_error: true,
                    });
                    ctx.request_repaint();
                    continue;
                };

                let fmt_label = options.format.label();
                let res = export_document_pages(doc, pdf_path, 1, 1, &options, &cancel, |p| {
                    let frac = if p.total_pages > 0 {
                        p.current_page as f32 / p.total_pages as f32
                    } else {
                        0.0
                    };
                    let _ = task_tx.send(TaskEvent::Progress {
                        fraction: frac,
                        label: format!(
                            "Exportando página {} de {} ({})...",
                            p.current_page, p.total_pages, fmt_label
                        ),
                    });
                    ctx.request_repaint();
                });

                match res {
                    Ok((exported, out_dir)) => {
                        let cancelled = cancel.load(Ordering::Relaxed);
                        if cancelled {
                            let _ = task_tx.send(TaskEvent::Finished {
                                message: format!(
                                    "Exportação cancelada ({exported} página(s) salva(s))."
                                ),
                                output_dir: Some(out_dir),
                                is_error: false,
                            });
                        } else {
                            if open_folder {
                                open_in_explorer(&out_dir);
                            }
                            let _ = task_tx.send(TaskEvent::Finished {
                                message: format!(
                                    "{exported} página(s) exportada(s) em {fmt_label} ({}).",
                                    options.dpi.label()
                                ),
                                output_dir: Some(out_dir),
                                is_error: false,
                            });
                        }
                    }
                    Err(e) => {
                        let msg = format!("Erro ao exportar: {e}");
                        log_diagnostic(&msg);
                        let _ = task_tx.send(TaskEvent::Finished {
                            message: msg,
                            output_dir: None,
                            is_error: true,
                        });
                    }
                }
                ctx.request_repaint();
            }
            WorkerCommand::ExtractImages {
                options,
                open_folder,
                cancel,
                task_tx,
            } => {
                let (Some(ref doc), Some(ref pdf_path)) = (&current_doc, &current_path) else {
                    let _ = task_tx.send(TaskEvent::Finished {
                        message: "Nenhum PDF aberto para extrair imagens.".to_string(),
                        output_dir: None,
                        is_error: true,
                    });
                    ctx.request_repaint();
                    continue;
                };

                let fmt_label = options.format.label();
                let res =
                    extract_images_from_document(doc, pdf_path, 1, 1, &options, &cancel, |p| {
                        let frac = if p.total_pages > 0 {
                            p.current_page as f32 / p.total_pages as f32
                        } else {
                            0.0
                        };
                        let _ = task_tx.send(TaskEvent::Progress {
                            fraction: frac,
                            label: format!(
                                "Analisando página {} de {} ({} imagem(ns) em {fmt_label})...",
                                p.current_page, p.total_pages, p.images_extracted
                            ),
                        });
                        ctx.request_repaint();
                    });

                match res {
                    Ok((extracted, duplicates, out_dir)) => {
                        let cancelled = cancel.load(Ordering::Relaxed);
                        if cancelled {
                            let _ = task_tx.send(TaskEvent::Finished {
                                message: format!(
                                    "Extração cancelada ({extracted} imagem(ns) salva(s))."
                                ),
                                output_dir: Some(out_dir),
                                is_error: false,
                            });
                        } else if extracted == 0 {
                            let _ = task_tx.send(TaskEvent::Finished {
                                message: "Nenhuma imagem embutida encontrada neste PDF."
                                    .to_string(),
                                output_dir: Some(out_dir),
                                is_error: false,
                            });
                        } else {
                            if open_folder {
                                open_in_explorer(&out_dir);
                            }
                            let dup_note = if duplicates > 0 {
                                format!(" ({duplicates} duplicada(s) ignorada(s))")
                            } else {
                                String::new()
                            };
                            let _ = task_tx.send(TaskEvent::Finished {
                                message: format!(
                                    "{extracted} imagem(ns) extraída(s) em {fmt_label}{dup_note}."
                                ),
                                output_dir: Some(out_dir),
                                is_error: false,
                            });
                        }
                    }
                    Err(e) => {
                        let msg = format!("Erro ao extrair imagens: {e}");
                        log_diagnostic(&msg);
                        let _ = task_tx.send(TaskEvent::Finished {
                            message: msg,
                            output_dir: None,
                            is_error: true,
                        });
                    }
                }
                ctx.request_repaint();
            }
        }
    }
}
