use eframe::egui;
use std::sync::Arc;
use system_control_center::{
    fonts, native_options, AppId, AppLaunchClient, LaunchFailure, SystemControlCenterApp, APP_ID,
    APP_TITLE, CURSOR_PRIMING_ICON, INITIAL_CONFIRMATION,
};

struct FakeLaunchClient;

impl AppLaunchClient for FakeLaunchClient {
    fn start(&self, _id: &AppId) -> Result<(), LaunchFailure> {
        Ok(())
    }
}

fn test_app() -> SystemControlCenterApp {
    SystemControlCenterApp::with_launcher_items_and_client(Vec::new(), Arc::new(FakeLaunchClient))
}

#[test]
fn it_exposes_the_window_title() {
    assert_eq!(APP_TITLE, "System Control Center");
}

#[test]
fn it_exposes_the_application_id() {
    assert_eq!(APP_ID, "system-control-center");
}

#[test]
fn it_sets_the_native_window_title_and_application_id() {
    let options = native_options(false);

    assert_eq!(options.viewport.title.as_deref(), Some(APP_TITLE));
    assert_eq!(options.viewport.app_id.as_deref(), Some(APP_ID));
}

#[test]
fn it_sets_the_native_windowed_mode() {
    let options = native_options(false);

    assert_eq!(options.viewport.fullscreen, Some(false));
}

#[test]
fn it_sets_the_native_fullscreen_mode() {
    let options = native_options(true);

    assert_eq!(options.viewport.fullscreen, Some(true));
}

#[test]
fn it_starts_without_a_confirmed_button_press() {
    let app = test_app();

    assert_eq!(app.button_presses(), 0);
    assert_eq!(app.confirmation_text(), INITIAL_CONFIRMATION);
}

#[test]
fn it_records_button_press_confirmation() {
    let mut app = test_app();

    app.register_button_press();
    app.register_button_press();

    assert_eq!(app.button_presses(), 2);
    assert_eq!(app.confirmation_text(), "Control action confirmed 2 times.");
}

#[test]
fn it_waits_for_pointer_position_before_cursor_priming() {
    let mut app = test_app();

    assert!(!app.prime_cursor_if_pointer_known(false));

    assert!(!app.cursor_primed());
}

#[test]
fn it_primes_cursor_once_after_pointer_position_is_known() {
    let mut app = test_app();

    assert!(app.prime_cursor_if_pointer_known(true));
    assert!(!app.prime_cursor_if_pointer_known(true));

    assert!(app.cursor_primed());
}

#[test]
fn it_uses_a_non_default_cursor_for_priming() {
    assert_ne!(CURSOR_PRIMING_ICON, egui::CursorIcon::Default);
}

#[test]
fn it_exposes_the_embedded_japanese_font_id() {
    assert_eq!(fonts::JAPANESE_FONT_ID, "noto_sans_cjk_jp");
}
