use eframe::egui;
use serde::Deserialize;
use std::{
    cmp::Ordering,
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherItem {
    pub label: String,
    pub short_label: String,
    pub color: (u8, u8, u8),
    pub command: Option<String>,
    pub source_path: PathBuf,
}

pub const LAUNCHER_TILE_WIDTH: f32 = 96.0;
pub const LAUNCHER_TILE_HEIGHT: f32 = 112.0;
pub const LAUNCHER_GRID_GAP: f32 = 18.0;
pub const DEFAULT_LAUNCHER_APPS_DIR: &str = "apps";
pub const DEFAULT_LAUNCHER_ICON_COLOR: (u8, u8, u8) = (39, 124, 236);

#[derive(Debug, Error)]
pub enum LauncherLoadError {
    #[error("launcher app source is not a directory: {path}")]
    NotDirectory { path: PathBuf },
    #[error("failed to read launcher app directory {path}: {source}")]
    ReadDirectory { path: PathBuf, source: io::Error },
}

#[derive(Debug, Error)]
pub enum LauncherItemParseError {
    #[error("invalid launcher app JSON in {path}: {source}")]
    InvalidJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("launcher app label is empty in {path}")]
    EmptyLabel { path: PathBuf },
    #[error("launcher app short label is empty in {path}")]
    EmptyShortLabel { path: PathBuf },
}

#[derive(Debug, Deserialize)]
struct LauncherItemJson {
    label: String,
    short_label: Option<String>,
    color: Option<[u8; 3]>,
    command: Option<String>,
}

pub fn launcher_grid_columns(available_width: f32) -> usize {
    let tile_with_gap = LAUNCHER_TILE_WIDTH + LAUNCHER_GRID_GAP;
    let columns = ((available_width + LAUNCHER_GRID_GAP) / tile_with_gap).floor() as usize;

    columns.clamp(1, 6)
}

pub fn launcher_grid_width(columns: usize) -> f32 {
    let columns = columns.clamp(1, 6) as f32;

    LAUNCHER_TILE_WIDTH * columns + LAUNCHER_GRID_GAP * (columns - 1.0)
}

pub fn default_launcher_apps_dir() -> PathBuf {
    PathBuf::from(DEFAULT_LAUNCHER_APPS_DIR)
}

pub fn load_default_launcher_items() -> Result<Vec<LauncherItem>, LauncherLoadError> {
    load_launcher_items_from_dir(default_launcher_apps_dir())
}

pub fn load_launcher_items_from_dir(
    directory: impl AsRef<Path>,
) -> Result<Vec<LauncherItem>, LauncherLoadError> {
    let directory = directory.as_ref();

    if !directory.exists() {
        return Ok(Vec::new());
    }

    if !directory.is_dir() {
        return Err(LauncherLoadError::NotDirectory {
            path: directory.to_owned(),
        });
    }

    let entries = fs::read_dir(directory).map_err(|source| LauncherLoadError::ReadDirectory {
        path: directory.to_owned(),
        source,
    })?;

    let mut items = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
            continue;
        }

        if let Ok(item) = load_launcher_item_from_file(&path) {
            items.push(item);
        }
    }

    sort_launcher_items(&mut items);

    Ok(items)
}

pub fn load_launcher_item_from_file(
    path: impl AsRef<Path>,
) -> Result<LauncherItem, LauncherItemParseError> {
    let path = path.as_ref();
    let contents =
        fs::read_to_string(path).map_err(|source| LauncherItemParseError::InvalidJson {
            path: path.to_owned(),
            source: serde_json::Error::io(source),
        })?;

    parse_launcher_item_json(&contents, path)
}

pub fn parse_launcher_item_json(
    contents: &str,
    source_path: impl AsRef<Path>,
) -> Result<LauncherItem, LauncherItemParseError> {
    let source_path = source_path.as_ref();
    let raw: LauncherItemJson =
        serde_json::from_str(contents).map_err(|source| LauncherItemParseError::InvalidJson {
            path: source_path.to_owned(),
            source,
        })?;

    let label = raw.label.trim().to_owned();
    if label.is_empty() {
        return Err(LauncherItemParseError::EmptyLabel {
            path: source_path.to_owned(),
        });
    }

    let short_label = match raw.short_label {
        Some(value) => {
            let value = value.trim().to_owned();
            if value.is_empty() {
                return Err(LauncherItemParseError::EmptyShortLabel {
                    path: source_path.to_owned(),
                });
            }
            value
        }
        None => {
            derive_short_label(&label).ok_or_else(|| LauncherItemParseError::EmptyShortLabel {
                path: source_path.to_owned(),
            })?
        }
    };

    let [red, green, blue] = raw.color.unwrap_or([
        DEFAULT_LAUNCHER_ICON_COLOR.0,
        DEFAULT_LAUNCHER_ICON_COLOR.1,
        DEFAULT_LAUNCHER_ICON_COLOR.2,
    ]);

    Ok(LauncherItem {
        label,
        short_label,
        color: (red, green, blue),
        command: raw.command,
        source_path: source_path.to_owned(),
    })
}

fn derive_short_label(label: &str) -> Option<String> {
    let words = label.split_whitespace().collect::<Vec<_>>();
    let short_label = if words.len() <= 1 {
        label.chars().take(3).collect::<String>()
    } else {
        words
            .iter()
            .take(3)
            .filter_map(|word| word.chars().next())
            .collect::<String>()
    };
    let short_label = short_label.to_ascii_uppercase();

    (!short_label.is_empty()).then_some(short_label)
}

fn sort_launcher_items(items: &mut [LauncherItem]) {
    items.sort_by(|left, right| {
        let label_order = left.label.to_lowercase().cmp(&right.label.to_lowercase());
        if label_order == Ordering::Equal {
            left.source_path
                .file_name()
                .cmp(&right.source_path.file_name())
        } else {
            label_order
        }
    });
}

pub(crate) fn show_launcher_grid(
    ui: &mut egui::Ui,
    items: &[LauncherItem],
) -> Option<LauncherItem> {
    let columns = launcher_grid_columns(ui.available_width());
    let mut activated_item = None;

    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(launcher_grid_width(columns), 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::Grid::new("app_launcher_grid")
                    .num_columns(columns)
                    .spacing(egui::vec2(LAUNCHER_GRID_GAP, 22.0))
                    .show(ui, |ui| {
                        for (index, item) in items.iter().enumerate() {
                            if show_launcher_tile(ui, item).clicked() {
                                activated_item = Some(item.clone());
                            }

                            if (index + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    });
            },
        );
    });

    activated_item
}

fn launcher_icon_color(item: &LauncherItem) -> egui::Color32 {
    let (red, green, blue) = item.color;

    egui::Color32::from_rgb(red, green, blue)
}

fn show_launcher_tile(ui: &mut egui::Ui, item: &LauncherItem) -> egui::Response {
    let tile_size = egui::vec2(LAUNCHER_TILE_WIDTH, LAUNCHER_TILE_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(tile_size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let painter = ui.painter();

        if response.hovered() || response.has_focus() {
            painter.rect_filled(rect, 18.0, visuals.weak_bg_fill);
        }

        let icon_size = 58.0;
        let icon_rect = egui::Rect::from_min_size(
            egui::pos2(rect.center().x - icon_size / 2.0, rect.top() + 8.0),
            egui::vec2(icon_size, icon_size),
        );
        painter.rect_filled(icon_rect, 16.0, launcher_icon_color(item));

        painter.text(
            icon_rect.center(),
            egui::Align2::CENTER_CENTER,
            &item.short_label,
            egui::FontId::proportional(17.0),
            egui::Color32::WHITE,
        );

        let label_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left(), icon_rect.bottom() + 8.0),
            egui::vec2(rect.width(), 34.0),
        );
        painter.text(
            label_rect.center_top(),
            egui::Align2::CENTER_TOP,
            &item.label,
            egui::FontId::proportional(13.0),
            ui.visuals().text_color(),
        );
    }

    response.on_hover_text(&item.label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_launcher_item_json_with_explicit_fields() {
        let item = parse_launcher_item_json(
            r#"{
                "label": "Network",
                "short_label": "NET",
                "color": [0, 150, 136],
                "command": "system-control-network"
            }"#,
            "network.json",
        )
        .expect("valid app JSON should parse");

        assert_eq!(item.label, "Network");
        assert_eq!(item.short_label, "NET");
        assert_eq!(item.color, (0, 150, 136));
        assert_eq!(item.command.as_deref(), Some("system-control-network"));
    }

    #[test]
    fn derives_missing_short_label_and_color() {
        let item = parse_launcher_item_json(r#"{ "label": "Power Manager" }"#, "power.json")
            .expect("missing optional fields should use defaults");

        assert_eq!(item.short_label, "PM");
        assert_eq!(item.color, DEFAULT_LAUNCHER_ICON_COLOR);
    }

    #[test]
    fn derives_single_word_short_label() {
        let item = parse_launcher_item_json(r#"{ "label": "Display" }"#, "display.json")
            .expect("single word label should derive a short label");

        assert_eq!(item.short_label, "DIS");
    }

    #[test]
    fn rejects_empty_labels() {
        assert!(matches!(
            parse_launcher_item_json(r#"{ "label": "   " }"#, "empty.json"),
            Err(LauncherItemParseError::EmptyLabel { .. })
        ));
    }

    #[test]
    fn returns_empty_list_for_missing_directory() {
        let directory = unique_test_path("missing");

        let items = load_launcher_items_from_dir(directory)
            .expect("missing directory should be an empty app source");

        assert!(items.is_empty());
    }

    #[test]
    fn returns_empty_list_for_empty_directory() {
        let directory = create_test_dir("empty");

        let items = load_launcher_items_from_dir(&directory)
            .expect("empty directory should be an empty app source");

        assert!(items.is_empty());

        remove_test_dir(directory);
    }

    #[test]
    fn loads_valid_json_files_from_directory_in_stable_order() {
        let directory = create_test_dir("valid");
        fs::write(
            directory.join("zeta.json"),
            r#"{ "label": "Updates", "short_label": "UPD" }"#,
        )
        .expect("test fixture should be writable");
        fs::write(
            directory.join("alpha.json"),
            r#"{ "label": "Audio", "short_label": "AUD" }"#,
        )
        .expect("test fixture should be writable");
        fs::write(directory.join("ignored.txt"), "not an app")
            .expect("test fixture should be writable");

        let items =
            load_launcher_items_from_dir(&directory).expect("valid launcher directory should load");

        assert_eq!(
            items
                .iter()
                .map(|item| item.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Audio", "Updates"]
        );

        remove_test_dir(directory);
    }

    #[test]
    fn skips_invalid_json_files_when_loading_directory() {
        let directory = create_test_dir("invalid");
        fs::write(directory.join("valid.json"), r#"{ "label": "Security" }"#)
            .expect("test fixture should be writable");
        fs::write(directory.join("broken.json"), "{").expect("test fixture should be writable");

        let items = load_launcher_items_from_dir(&directory)
            .expect("invalid app files should not prevent valid apps from loading");

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].label, "Security");

        remove_test_dir(directory);
    }

    #[test]
    fn errors_when_source_path_is_not_directory() {
        let directory = create_test_dir("file-source");
        let source = directory.join("apps.json");
        fs::write(&source, r#"{ "label": "Settings" }"#).expect("test fixture should be writable");

        assert!(matches!(
            load_launcher_items_from_dir(&source),
            Err(LauncherLoadError::NotDirectory { .. })
        ));

        remove_test_dir(directory);
    }

    #[test]
    fn calculates_launcher_columns_from_available_width() {
        assert_eq!(launcher_grid_columns(80.0), 1);
        assert_eq!(launcher_grid_columns(240.0), 2);
        assert_eq!(launcher_grid_columns(800.0), 6);
    }

    #[test]
    fn calculates_launcher_grid_width_from_columns() {
        assert_eq!(launcher_grid_width(1), LAUNCHER_TILE_WIDTH);
        assert_eq!(
            launcher_grid_width(3),
            LAUNCHER_TILE_WIDTH * 3.0 + LAUNCHER_GRID_GAP * 2.0
        );
        assert_eq!(
            launcher_grid_width(12),
            LAUNCHER_TILE_WIDTH * 6.0 + LAUNCHER_GRID_GAP * 5.0
        );
    }

    fn create_test_dir(name: &str) -> PathBuf {
        let directory = unique_test_path(name);
        fs::create_dir_all(&directory).expect("test directory should be created");
        directory
    }

    fn unique_test_path(name: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "system-control-center-launcher-{name}-{}-{timestamp}",
            std::process::id()
        ))
    }

    fn remove_test_dir(directory: PathBuf) {
        fs::remove_dir_all(directory).expect("test directory should be removed");
    }
}
