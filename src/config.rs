use serde::Deserialize;
use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

use crate::launcher::DEFAULT_LAUNCHER_APPS_DIR;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartupArgs {
    config_path: Option<PathBuf>,
}

impl StartupArgs {
    pub fn config_path(&self) -> Option<&Path> {
        self.config_path.as_deref()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StartupConfig {
    launcher_apps_dir: PathBuf,
    fullscreen: bool,
}

impl StartupConfig {
    pub fn launcher_apps_dir(&self) -> &Path {
        &self.launcher_apps_dir
    }

    pub fn fullscreen(&self) -> bool {
        self.fullscreen
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, StartupConfigError> {
        let path = path.as_ref();
        let contents = fs::read_to_string(path).map_err(|source| StartupConfigError::Read {
            path: path.to_owned(),
            source,
        })?;

        parse_startup_config_json(&contents, Some(path))
    }
}

impl Default for StartupConfig {
    fn default() -> Self {
        Self {
            launcher_apps_dir: PathBuf::from(DEFAULT_LAUNCHER_APPS_DIR),
            fullscreen: false,
        }
    }
}

#[derive(Debug, Error)]
pub enum StartupArgumentError {
    #[error("unknown startup argument: {argument}")]
    UnknownArgument { argument: String },
    #[error("--config requires a path")]
    MissingConfigPath,
    #[error("--config can only be provided once")]
    DuplicateConfigPath,
}

#[derive(Debug, Error)]
pub enum StartupConfigError {
    #[error(transparent)]
    Argument(#[from] StartupArgumentError),
    #[error("failed to read startup configuration {path}: {source}")]
    Read { path: PathBuf, source: io::Error },
    #[error("invalid startup configuration JSON in {path}: {source}")]
    InvalidJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("startup configuration apps_dir must not be empty")]
    EmptyAppsDir,
}

#[derive(Debug, Deserialize)]
struct StartupConfigJson {
    apps_dir: Option<String>,
    fullscreen: Option<bool>,
}

pub fn parse_startup_args<I>(args: I) -> Result<StartupArgs, StartupArgumentError>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = args.into_iter();
    let mut config_path = None;

    while let Some(argument) = args.next() {
        if argument == "--config" {
            if config_path.is_some() {
                return Err(StartupArgumentError::DuplicateConfigPath);
            }

            let Some(path) = args.next() else {
                return Err(StartupArgumentError::MissingConfigPath);
            };
            config_path = Some(PathBuf::from(path));
        } else {
            return Err(StartupArgumentError::UnknownArgument {
                argument: argument.to_string_lossy().into_owned(),
            });
        }
    }

    Ok(StartupArgs { config_path })
}

pub fn load_startup_config_from_args<I>(args: I) -> Result<StartupConfig, StartupConfigError>
where
    I: IntoIterator<Item = OsString>,
{
    let args = parse_startup_args(args)?;

    match args.config_path() {
        Some(path) => StartupConfig::from_file(path),
        None => Ok(StartupConfig::default()),
    }
}

fn parse_startup_config_json(
    contents: &str,
    source_path: Option<&Path>,
) -> Result<StartupConfig, StartupConfigError> {
    let raw: StartupConfigJson =
        serde_json::from_str(contents).map_err(|source| StartupConfigError::InvalidJson {
            path: source_path
                .unwrap_or_else(|| Path::new("<inline>"))
                .to_owned(),
            source,
        })?;

    let apps_dir = raw
        .apps_dir
        .unwrap_or_else(|| DEFAULT_LAUNCHER_APPS_DIR.to_owned());
    let apps_dir = apps_dir.trim();
    if apps_dir.is_empty() {
        return Err(StartupConfigError::EmptyAppsDir);
    }

    Ok(StartupConfig {
        launcher_apps_dir: resolve_apps_dir(Path::new(apps_dir), source_path),
        fullscreen: raw.fullscreen.unwrap_or(false),
    })
}

fn resolve_apps_dir(apps_dir: &Path, source_path: Option<&Path>) -> PathBuf {
    if apps_dir.is_absolute() {
        return apps_dir.to_owned();
    }

    source_path
        .and_then(Path::parent)
        .map_or_else(|| apps_dir.to_owned(), |parent| parent.join(apps_dir))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn parses_no_startup_arguments_as_default_configuration() {
        let config =
            load_startup_config_from_args([]).expect("empty startup arguments should use defaults");

        assert_eq!(
            config.launcher_apps_dir(),
            Path::new(DEFAULT_LAUNCHER_APPS_DIR)
        );
        assert!(!config.fullscreen());
    }

    #[test]
    fn parses_config_path_argument() {
        let args = parse_startup_args([
            OsString::from("--config"),
            OsString::from("config/system-control-center.json"),
        ])
        .expect("config path should parse");

        assert_eq!(
            args.config_path(),
            Some(Path::new("config/system-control-center.json"))
        );
    }

    #[test]
    fn loads_config_file_from_startup_arguments() {
        let directory = create_test_dir("startup-args");
        let apps_dir = directory.join("configured-apps");
        let config_path = directory.join("system-control-center.json");
        fs::write(
            &config_path,
            format!(r#"{{ "apps_dir": "{}" }}"#, apps_dir.display()),
        )
        .expect("test config should be writable");

        let config = load_startup_config_from_args([
            OsString::from("--config"),
            config_path.into_os_string(),
        ])
        .expect("config path argument should load config file");

        assert_eq!(config.launcher_apps_dir(), apps_dir);
        assert!(!config.fullscreen());

        remove_test_dir(directory);
    }

    #[test]
    fn rejects_missing_config_path() {
        assert!(matches!(
            parse_startup_args([OsString::from("--config")]),
            Err(StartupArgumentError::MissingConfigPath)
        ));
    }

    #[test]
    fn rejects_duplicate_config_paths() {
        assert!(matches!(
            parse_startup_args([
                OsString::from("--config"),
                OsString::from("first.json"),
                OsString::from("--config"),
                OsString::from("second.json"),
            ]),
            Err(StartupArgumentError::DuplicateConfigPath)
        ));
    }

    #[test]
    fn rejects_unknown_startup_arguments() {
        assert!(matches!(
            parse_startup_args([OsString::from("--apps-dir")]),
            Err(StartupArgumentError::UnknownArgument { .. })
        ));
    }

    #[test]
    fn loads_relative_apps_dir_from_config_parent() {
        let directory = create_test_dir("relative");
        let config_path = directory.join("system-control-center.json");
        fs::write(&config_path, r#"{ "apps_dir": "apps" }"#)
            .expect("test config should be writable");

        let config = StartupConfig::from_file(&config_path).expect("valid config should be loaded");

        assert_eq!(config.launcher_apps_dir(), directory.join("apps"));

        remove_test_dir(directory);
    }

    #[test]
    fn loads_absolute_apps_dir_as_is() {
        let directory = create_test_dir("absolute");
        let apps_dir = directory.join("launcher-apps");
        let config_path = directory.join("system-control-center.json");
        fs::write(
            &config_path,
            format!(r#"{{ "apps_dir": "{}" }}"#, apps_dir.display()),
        )
        .expect("test config should be writable");

        let config = StartupConfig::from_file(&config_path).expect("valid config should be loaded");

        assert_eq!(config.launcher_apps_dir(), apps_dir);

        remove_test_dir(directory);
    }

    #[test]
    fn omitted_apps_dir_defaults_relative_to_config_parent() {
        let directory = create_test_dir("omitted");
        let config_path = directory.join("system-control-center.json");
        fs::write(&config_path, "{}").expect("test config should be writable");

        let config = StartupConfig::from_file(&config_path).expect("valid config should be loaded");

        assert_eq!(
            config.launcher_apps_dir(),
            directory.join(DEFAULT_LAUNCHER_APPS_DIR)
        );

        remove_test_dir(directory);
    }

    #[test]
    fn omitted_fullscreen_defaults_to_windowed_mode() {
        let config = parse_startup_config_json("{}", None).expect("valid config should be loaded");

        assert!(!config.fullscreen());
    }

    #[test]
    fn loads_fullscreen_from_config_file() {
        let config = parse_startup_config_json(r#"{ "fullscreen": true }"#, None)
            .expect("valid config should be loaded");

        assert!(config.fullscreen());
    }

    #[test]
    fn loads_windowed_mode_from_config_file() {
        let config = parse_startup_config_json(r#"{ "fullscreen": false }"#, None)
            .expect("valid config should be loaded");

        assert!(!config.fullscreen());
    }

    #[test]
    fn rejects_empty_apps_dir() {
        assert!(matches!(
            parse_startup_config_json(r#"{ "apps_dir": "   " }"#, None),
            Err(StartupConfigError::EmptyAppsDir)
        ));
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
            "system-control-center-config-{name}-{}-{timestamp}",
            std::process::id()
        ))
    }

    fn remove_test_dir(directory: PathBuf) {
        fs::remove_dir_all(directory).expect("test directory should be removed");
    }
}
