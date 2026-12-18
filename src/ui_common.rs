use egui::{Color32, ColorImage, CornerRadius, Stroke, Style, TextureHandle, TextureOptions, Visuals};
use std::path::Path;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Loads the embedded 256x256 PNG icon as egui::IconData for viewport initialization.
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

/// Loads the embedded 256x256 PNG icon as an egui TextureHandle for the toolbar & welcome screen.
pub fn load_app_icon_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let bytes = include_bytes!("../assets/icon_256.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    let color_image = ColorImage::from_rgba_unmultiplied(
        [width as usize, height as usize],
        img.as_raw(),
    );
    Some(ctx.load_texture("pdf2img_app_icon", color_image, TextureOptions::LINEAR))
}

/// Explicitly sets BOTH `ICON_BIG` (Windows Taskbar / Alt+Tab) and `ICON_SMALL` (Title bar)
/// directly from the Win32 embedded `.ico` resource ID 1.
/// Workaround for `egui-winit` 0.31 only setting `window_icon` (`ICON_SMALL`) and leaving `ICON_BIG` unset.
#[cfg(target_os = "windows")]
pub fn apply_win32_taskbar_icon(cc: &eframe::CreationContext<'_>) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;

    const IMAGE_ICON: u32 = 1;
    const LR_DEFAULTCOLOR: u32 = 0x0000_0000;
    const LR_SHARED: u32 = 0x0000_8000;
    const WM_SETICON: u32 = 0x0080;
    const ICON_SMALL: usize = 0;
    const ICON_BIG: usize = 1;
    const SM_CXICON: i32 = 11;
    const SM_CYICON: i32 = 12;
    const SM_CXSMICON: i32 = 49;
    const SM_CYSMICON: i32 = 50;
    const GCLP_HICON: i32 = -14;
    const GCLP_HICONSM: i32 = -34;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(lp_module_name: *const u16) -> *mut c_void;
    }

    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(n_index: i32) -> i32;
        fn LoadImageW(
            hinst: *mut c_void,
            name: *const u16,
            img_type: u32,
            cx: i32,
            cy: i32,
            fu_load: u32,
        ) -> *mut c_void;
        fn SendMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn SetClassLongPtrW(hwnd: *mut c_void, n_index: i32, dw_new_long: isize) -> isize;
    }

    let Ok(wh) = cc.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(win32) = wh.as_raw() else {
        return;
    };
    let hwnd = win32.hwnd.get() as *mut c_void;

    unsafe {
        let hinst = GetModuleHandleW(std::ptr::null());
        if hinst.is_null() {
            return;
        }
        // MAKEINTRESOURCEW(1) matches build.rs `set_icon_with_id(..., "1")`
        let res_id = 1usize as *const u16;

        let cx_big = GetSystemMetrics(SM_CXICON).max(32);
        let cy_big = GetSystemMetrics(SM_CYICON).max(32);
        let hicon_big = LoadImageW(
            hinst,
            res_id,
            IMAGE_ICON,
            cx_big,
            cy_big,
            LR_DEFAULTCOLOR | LR_SHARED,
        );

        let cx_sm = GetSystemMetrics(SM_CXSMICON).max(16);
        let cy_sm = GetSystemMetrics(SM_CYSMICON).max(16);
        let hicon_sm = LoadImageW(
            hinst,
            res_id,
            IMAGE_ICON,
            cx_sm,
            cy_sm,
            LR_DEFAULTCOLOR | LR_SHARED,
        );

        if !hicon_big.is_null() {
            SetClassLongPtrW(hwnd, GCLP_HICON, hicon_big as isize);
            SendMessageW(hwnd, WM_SETICON, ICON_BIG, hicon_big as isize);
        }
        if !hicon_sm.is_null() {
            SetClassLongPtrW(hwnd, GCLP_HICONSM, hicon_sm as isize);
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL, hicon_sm as isize);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_win32_taskbar_icon(_cc: &eframe::CreationContext<'_>) {}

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
