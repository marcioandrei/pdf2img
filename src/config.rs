use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputFormat {
    Jpg,
    Png,
    Jpx,
}

impl OutputFormat {
    pub fn extension(self) -> &'static str {
        match self {
            OutputFormat::Jpg => "jpg",
            OutputFormat::Png => "png",
            OutputFormat::Jpx => "jpx",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            OutputFormat::Jpg => "JPG",
            OutputFormat::Png => "PNG",
            OutputFormat::Jpx => "JPX",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => Some(OutputFormat::Jpg),
            "png" => Some(OutputFormat::Png),
            "jpx" | "jp2" | "j2k" => Some(OutputFormat::Jpx),
            _ => None,
        }
    }

    pub const ALL: [OutputFormat; 3] = [OutputFormat::Jpg, OutputFormat::Png, OutputFormat::Jpx];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DpiPreset {
    Dpi150,
    Dpi300,
    Dpi600,
    AutoMax,
}

impl DpiPreset {
    pub fn label(self) -> &'static str {
        match self {
            DpiPreset::Dpi150 => "150 DPI",
            DpiPreset::Dpi300 => "300 DPI",
            DpiPreset::Dpi600 => "600 DPI",
            DpiPreset::AutoMax => "Auto (Máx.)",
        }
    }

    pub fn from_u32_opt(dpi: u32) -> Self {
        match dpi {
            0..=200 => DpiPreset::Dpi150,
            201..=450 => DpiPreset::Dpi300,
            _ => DpiPreset::Dpi600,
        }
    }

    pub const ALL: [DpiPreset; 4] = [
        DpiPreset::Dpi150,
        DpiPreset::Dpi300,
        DpiPreset::Dpi600,
        DpiPreset::AutoMax,
    ];
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub format: OutputFormat,
    pub dpi: DpiPreset,
    pub jpg_quality: u8,
    pub deduplicate_images: bool,
    pub open_folder_on_finish: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            format: OutputFormat::Jpg,
            dpi: DpiPreset::Dpi300, // Starts at 300 DPI as requested
            jpg_quality: 96,
            deduplicate_images: true,
            open_folder_on_finish: true,
        }
    }
}

impl AppConfig {
    fn config_path() -> Option<PathBuf> {
        ProjectDirs::from("br", "MarcioGuimaraes", "pdf2img")
            .map(|dirs| dirs.config_dir().join("config.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&path, json);
        }
    }
}
