use eframe::egui;

use crate::launcher::{self, LauncherItem};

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
}
