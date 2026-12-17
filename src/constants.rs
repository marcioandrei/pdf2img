pub const APP_NAME: &str = "pdf2img";
pub const APP_VERSION: &str = "1.0.0";
pub const AUTHOR_NAME: &str = "Márcio Guimarães";
pub const COPYRIGHT_SHORT: &str = "© 2026 Márcio Guimarães";
pub const COPYRIGHT_FULL: &str = "© 2026 Márcio Guimarães. Todos os direitos reservados.";

pub fn window_title(file_name: Option<&str>) -> String {
    match file_name {
        Some(name) => format!("{name} — {APP_NAME} — {AUTHOR_NAME}"),
        None => format!("{APP_NAME} — {AUTHOR_NAME}"),
    }
}
