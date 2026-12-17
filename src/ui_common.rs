use egui::{Color32, CornerRadius, Stroke, Style, Visuals};
use std::path::Path;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Loads the embedded 256x256 PNG icon as egui::IconData for the window title bar & taskbar.
pub fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icon_256.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

/// Opens a folder in Windows Explorer cleanly.
pub fn open_in_explorer(dir: &Path) {
    let mut cmd = Command::new("explorer.exe");
    cmd.arg(dir);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let _ = cmd.spawn();
}

/// Applies a clean, modern, minimalist visual style (refined dark palette with crisp contrast).
pub fn apply_minimalist_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);

    let mut visuals = Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(24, 27, 34);
    visuals.window_fill = Color32::from_rgb(30, 34, 43);
    visuals.extreme_bg_color = Color32::from_rgb(18, 20, 26);
    visuals.faint_bg_color = Color32::from_rgb(34, 39, 49);

    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(30, 34, 43);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(226, 232, 240));
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(51, 59, 74));

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(42, 48, 60);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(42, 48, 60);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(236, 241, 248));
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(60, 69, 86));
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(55, 64, 80);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(55, 64, 80);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(96, 165, 250));
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = Color32::from_rgb(37, 99, 235);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = Color32::from_rgb(37, 99, 235);
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::from_rgb(147, 197, 253));

    let mut style = Style::default();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    ctx.set_style(style);
}
