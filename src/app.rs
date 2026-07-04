use eframe::egui;
use std::path::Path;

use crate::launcher::{self, LauncherItem, LauncherLoadError};

pub const APP_ID: &str = "system-control-center";
pub const APP_TITLE: &str = "System Control Center";
pub const STATUS_LABEL: &str = "System control center is running.";
pub const BUTTON_LABEL: &str = "Confirm control action";
pub const INITIAL_CONFIRMATION: &str = "No control action has been confirmed yet.";
pub const CURSOR_PRIMING_ICON: egui::CursorIcon = egui::CursorIcon::Crosshair;

#[derive(Debug)]
pub struct SystemControlCenterApp {
    button_presses: u32,
    cursor_primed: bool,
    launcher_items: Vec<LauncherItem>,
}

impl SystemControlCenterApp {
    pub fn new() -> Self {
        Self {
            button_presses: 0,
            cursor_primed: false,
            launcher_items: launcher::load_default_launcher_items().unwrap_or_default(),
        }
    }

    pub fn new_with_launcher_apps_dir(
        directory: impl AsRef<Path>,
    ) -> Result<Self, LauncherLoadError> {
        Ok(Self {
            button_presses: 0,
            cursor_primed: false,
            launcher_items: launcher::load_launcher_items_from_dir(directory)?,
        })
    }

    pub fn button_presses(&self) -> u32 {
        self.button_presses
    }

    pub fn cursor_primed(&self) -> bool {
        self.cursor_primed
    }

    pub fn launcher_items(&self) -> &[LauncherItem] {
        &self.launcher_items
    }

    pub fn register_button_press(&mut self) {
        self.button_presses += 1;
    }

    pub fn prime_cursor_if_pointer_known(&mut self, pointer_known: bool) -> bool {
        if self.cursor_primed || !pointer_known {
            return false;
        }

        self.cursor_primed = true;
        true
    }

    pub fn confirmation_text(&self) -> String {
        match self.button_presses {
            0 => INITIAL_CONFIRMATION.to_owned(),
            1 => "Control action confirmed 1 time.".to_owned(),
            count => format!("Control action confirmed {count} times."),
        }
    }
}

impl Default for SystemControlCenterApp {
    fn default() -> Self {
        Self::new()
    }
}

impl eframe::App for SystemControlCenterApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        crate::view::show_control_center(self, ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_without_confirmed_actions() {
        let app = SystemControlCenterApp::new();

        assert_eq!(app.button_presses(), 0);
        assert_eq!(app.confirmation_text(), INITIAL_CONFIRMATION);
        assert!(!app.cursor_primed());
    }

    #[test]
    fn formats_singular_and_plural_confirmation_text() {
        let mut app = SystemControlCenterApp::new();

        app.register_button_press();
        assert_eq!(app.confirmation_text(), "Control action confirmed 1 time.");

        app.register_button_press();
        assert_eq!(app.confirmation_text(), "Control action confirmed 2 times.");
    }

    #[test]
    fn primes_cursor_once_after_pointer_position_is_known() {
        let mut app = SystemControlCenterApp::new();

        assert!(!app.prime_cursor_if_pointer_known(false));
        assert!(!app.cursor_primed());

        assert!(app.prime_cursor_if_pointer_known(true));
        assert!(!app.prime_cursor_if_pointer_known(true));
        assert!(app.cursor_primed());
    }

    #[test]
    fn starts_with_launcher_items_from_configured_directory() {
        let directory = create_test_dir("configured");
        std::fs::write(directory.join("network.json"), r#"{ "label": "Network" }"#)
            .expect("test fixture should be writable");

        let app = SystemControlCenterApp::new_with_launcher_apps_dir(&directory)
            .expect("configured launcher directory should load");

        assert_eq!(app.launcher_items().len(), 1);
        assert_eq!(app.launcher_items()[0].label, "Network");

        remove_test_dir(directory);
    }

    #[test]
    fn starts_with_empty_launcher_items_for_missing_configured_directory() {
        let directory = unique_test_path("missing-configured");

        let app = SystemControlCenterApp::new_with_launcher_apps_dir(directory)
            .expect("missing launcher directory should be allowed");

        assert!(app.launcher_items().is_empty());
    }

    #[test]
    fn errors_when_configured_launcher_source_is_not_directory() {
        let directory = create_test_dir("configured-file");
        let file_path = directory.join("apps.json");
        std::fs::write(&file_path, r#"{ "label": "Network" }"#)
            .expect("test fixture should be writable");

        assert!(matches!(
            SystemControlCenterApp::new_with_launcher_apps_dir(&file_path),
            Err(LauncherLoadError::NotDirectory { .. })
        ));

        remove_test_dir(directory);
    }

    fn create_test_dir(name: &str) -> std::path::PathBuf {
        let directory = unique_test_path(name);
        std::fs::create_dir_all(&directory).expect("test directory should be created");
        directory
    }

    fn unique_test_path(name: &str) -> std::path::PathBuf {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "system-control-center-app-{name}-{}-{timestamp}",
            std::process::id()
        ))
    }

    fn remove_test_dir(directory: std::path::PathBuf) {
        std::fs::remove_dir_all(directory).expect("test directory should be removed");
    }
}
