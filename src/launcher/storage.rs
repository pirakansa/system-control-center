use serde::Deserialize;
use std::{
    cmp::Ordering,
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

use super::{AppId, AppIdError, LauncherDefinition, DEFAULT_LAUNCHER_ICON_COLOR};

pub const DEFAULT_LAUNCHER_APPS_DIR: &str = "apps";
pub const LAUNCHER_FILE_NAME: &str = "launcher.json";

#[derive(Debug, Error)]
pub enum LauncherLoadError {
    #[error("launcher app source is not a directory: {path}")]
    NotDirectory { path: PathBuf },
    #[error("failed to read launcher app directory {path}: {source}")]
    ReadDirectory { path: PathBuf, source: io::Error },
}

#[derive(Debug, Error)]
pub enum LauncherDefinitionParseError {
    #[error("invalid launcher app JSON in {path}: {source}")]
    InvalidJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("invalid launcher app ID in {path}")]
    InvalidId { path: PathBuf, source: AppIdError },
    #[error("launcher app directory does not match its ID in {path}")]
    DirectoryMismatch { path: PathBuf },
    #[error("launcher app label is empty in {path}")]
    EmptyLabel { path: PathBuf },
    #[error("launcher app short label is empty in {path}")]
    EmptyShortLabel { path: PathBuf },
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LauncherItemJson {
    id: String,
    label: String,
    short_label: Option<String>,
    color: Option<[u8; 3]>,
    #[serde(default)]
    auto_start: bool,
}

pub fn default_launcher_apps_dir() -> PathBuf {
    PathBuf::from(DEFAULT_LAUNCHER_APPS_DIR)
}

pub fn load_default_launcher_items() -> Result<Vec<LauncherDefinition>, LauncherLoadError> {
    load_launcher_items_from_dir(default_launcher_apps_dir())
}

pub fn load_launcher_items_from_dir(
    directory: impl AsRef<Path>,
) -> Result<Vec<LauncherDefinition>, LauncherLoadError> {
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
        let app_directory = entry.path();
        if !app_directory.is_dir() {
            continue;
        }

        let launcher_path = app_directory.join(LAUNCHER_FILE_NAME);
        if !launcher_path.is_file() {
            continue;
        }

        if let Ok(item) = load_launcher_item_from_file(&launcher_path) {
            items.push(item);
        }
    }

    sort_launcher_items(&mut items);
    Ok(items)
}

pub fn load_launcher_item_from_file(
    path: impl AsRef<Path>,
) -> Result<LauncherDefinition, LauncherDefinitionParseError> {
    let path = path.as_ref();
    let contents =
        fs::read_to_string(path).map_err(|source| LauncherDefinitionParseError::InvalidJson {
            path: path.to_owned(),
            source: serde_json::Error::io(source),
        })?;

    parse_launcher_item_json(&contents, path)
}

pub fn parse_launcher_item_json(
    contents: &str,
    source_path: impl AsRef<Path>,
) -> Result<LauncherDefinition, LauncherDefinitionParseError> {
    let source_path = source_path.as_ref();
    let raw: LauncherItemJson = serde_json::from_str(contents).map_err(|source| {
        LauncherDefinitionParseError::InvalidJson {
            path: source_path.to_owned(),
            source,
        }
    })?;

    let id = raw
        .id
        .parse::<AppId>()
        .map_err(|source| LauncherDefinitionParseError::InvalidId {
            path: source_path.to_owned(),
            source,
        })?;
    validate_directory_name(&id, source_path)?;

    let label = parse_required_label(&raw.label, source_path)?;
    let short_label = parse_short_label(raw.short_label, &label, source_path)?;
    let [red, green, blue] = raw.color.unwrap_or([
        DEFAULT_LAUNCHER_ICON_COLOR.0,
        DEFAULT_LAUNCHER_ICON_COLOR.1,
        DEFAULT_LAUNCHER_ICON_COLOR.2,
    ]);

    Ok(LauncherDefinition {
        id,
        label,
        short_label,
        color: (red, green, blue),
        auto_start: raw.auto_start,
    })
}

fn validate_directory_name(
    id: &AppId,
    source_path: &Path,
) -> Result<(), LauncherDefinitionParseError> {
    let directory_name = source_path
        .parent()
        .and_then(Path::file_name)
        .and_then(|name| name.to_str());
    if directory_name != Some(id.as_str()) {
        return Err(LauncherDefinitionParseError::DirectoryMismatch {
            path: source_path.to_owned(),
        });
    }
    Ok(())
}

fn parse_required_label(
    label: &str,
    source_path: &Path,
) -> Result<String, LauncherDefinitionParseError> {
    let label = label.trim().to_owned();
    if label.is_empty() {
        return Err(LauncherDefinitionParseError::EmptyLabel {
            path: source_path.to_owned(),
        });
    }
    Ok(label)
}

fn parse_short_label(
    short_label: Option<String>,
    label: &str,
    source_path: &Path,
) -> Result<String, LauncherDefinitionParseError> {
    match short_label {
        Some(value) => {
            let value = value.trim().to_owned();
            if value.is_empty() {
                return Err(LauncherDefinitionParseError::EmptyShortLabel {
                    path: source_path.to_owned(),
                });
            }
            Ok(value)
        }
        None => {
            derive_short_label(label).ok_or_else(|| LauncherDefinitionParseError::EmptyShortLabel {
                path: source_path.to_owned(),
            })
        }
    }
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
    }
    .to_ascii_uppercase();

    (!short_label.is_empty()).then_some(short_label)
}

fn sort_launcher_items(items: &mut [LauncherDefinition]) {
    items.sort_by(|left, right| {
        let label_order = left.label.to_lowercase().cmp(&right.label.to_lowercase());
        if label_order == Ordering::Equal {
            left.id.as_str().cmp(right.id.as_str())
        } else {
            label_order
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_strict_launcher_definition() {
        let item = parse_launcher_item_json(
            r#"{
                "id": "network",
                "label": "Network",
                "short_label": "NET",
                "color": [0, 150, 136],
                "auto_start": true
            }"#,
            "apps/network/launcher.json",
        )
        .expect("valid definition should parse");

        assert_eq!(item.id.as_str(), "network");
        assert_eq!(item.color, (0, 150, 136));
        assert!(item.auto_start);
    }

    #[test]
    fn defaults_optional_fields() {
        let item = parse_launcher_item_json(
            r#"{ "id": "power", "label": "Power Manager" }"#,
            "apps/power/launcher.json",
        )
        .expect("optional fields should default");

        assert_eq!(item.short_label, "PM");
        assert_eq!(item.color, DEFAULT_LAUNCHER_ICON_COLOR);
        assert!(!item.auto_start);
    }

    #[test]
    fn rejects_missing_id_and_unknown_fields() {
        for contents in [
            r#"{ "label": "Network" }"#,
            r#"{ "id": "network", "label": "Network", "command": "app" }"#,
            r#"{ "id": "network", "label": "Network", "unit": "other.service" }"#,
        ] {
            assert!(matches!(
                parse_launcher_item_json(contents, "apps/network/launcher.json"),
                Err(LauncherDefinitionParseError::InvalidJson { .. })
            ));
        }
    }

    #[test]
    fn rejects_invalid_id_and_directory_mismatch() {
        assert!(matches!(
            parse_launcher_item_json(
                r#"{ "id": "Network", "label": "Network" }"#,
                "apps/Network/launcher.json"
            ),
            Err(LauncherDefinitionParseError::InvalidId { .. })
        ));
        assert!(matches!(
            parse_launcher_item_json(
                r#"{ "id": "network", "label": "Network" }"#,
                "apps/wifi/launcher.json"
            ),
            Err(LauncherDefinitionParseError::DirectoryMismatch { .. })
        ));
    }

    #[test]
    fn rejects_empty_labels() {
        assert!(matches!(
            parse_launcher_item_json(
                r#"{ "id": "network", "label": "   " }"#,
                "apps/network/launcher.json"
            ),
            Err(LauncherDefinitionParseError::EmptyLabel { .. })
        ));
        assert!(matches!(
            parse_launcher_item_json(
                r#"{ "id": "network", "label": "Network", "short_label": " " }"#,
                "apps/network/launcher.json"
            ),
            Err(LauncherDefinitionParseError::EmptyShortLabel { .. })
        ));
    }

    #[test]
    fn loads_only_nested_launcher_files_and_skips_invalid_apps() {
        let directory = create_test_dir("nested");
        write_app(
            &directory,
            "updates",
            r#"{ "id": "updates", "label": "Updates" }"#,
        );
        write_app(
            &directory,
            "audio",
            r#"{ "id": "audio", "label": "Audio" }"#,
        );
        write_app(
            &directory,
            "zeta",
            r#"{ "id": "zeta", "label": "Settings" }"#,
        );
        write_app(
            &directory,
            "alpha",
            r#"{ "id": "alpha", "label": "settings" }"#,
        );
        write_app(
            &directory,
            "broken",
            r#"{ "id": "broken", "label": "Audio", "command": "no" }"#,
        );
        fs::write(
            directory.join("legacy.json"),
            r#"{ "id": "legacy", "label": "Legacy" }"#,
        )
        .expect("legacy fixture should be writable");

        let items = load_launcher_items_from_dir(&directory).expect("directory should load");

        assert_eq!(
            items
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            vec!["audio", "alpha", "zeta", "updates"]
        );
        remove_test_dir(directory);
    }

    #[test]
    fn missing_directory_is_empty_and_file_source_is_rejected() {
        let missing = unique_test_path("missing");
        assert!(load_launcher_items_from_dir(missing).unwrap().is_empty());

        let empty = create_test_dir("empty");
        assert!(load_launcher_items_from_dir(&empty).unwrap().is_empty());
        remove_test_dir(empty);

        let directory = create_test_dir("file");
        let file = directory.join("apps");
        fs::write(&file, "not a directory").expect("fixture should be writable");
        assert!(matches!(
            load_launcher_items_from_dir(&file),
            Err(LauncherLoadError::NotDirectory { .. })
        ));
        remove_test_dir(directory);
    }

    fn write_app(directory: &Path, id: &str, contents: &str) {
        let app_directory = directory.join(id);
        fs::create_dir_all(&app_directory).expect("app directory should be created");
        fs::write(app_directory.join(LAUNCHER_FILE_NAME), contents)
            .expect("launcher fixture should be writable");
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
