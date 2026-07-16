use eframe::egui;
use std::{path::Path, sync::Arc};

use crate::launcher::{
    self, default_launch_client, AppId, AppLaunchClient, LaunchState, LaunchWorker, LauncherItem,
    LauncherLoadError,
};

pub const APP_ID: &str = "system-control-center";
pub const APP_TITLE: &str = "System Control Center";
pub const STATUS_LABEL: &str = "System control center is running.";
pub const BUTTON_LABEL: &str = "Confirm control action";
pub const INITIAL_CONFIRMATION: &str = "No control action has been confirmed yet.";
pub const CURSOR_PRIMING_ICON: egui::CursorIcon = egui::CursorIcon::Crosshair;

pub struct SystemControlCenterApp {
    button_presses: u32,
    cursor_primed: bool,
    launcher_items: Vec<LauncherItem>,
    launch_worker: LaunchWorker,
}

impl SystemControlCenterApp {
    pub fn new() -> Self {
        Self::with_launcher_items_and_client(
            launcher::load_default_launcher_items().unwrap_or_default(),
            default_launch_client(),
        )
    }

    pub fn new_with_launcher_apps_dir(
        directory: impl AsRef<Path>,
    ) -> Result<Self, LauncherLoadError> {
        Ok(Self::with_launcher_items_and_client(
            launcher::load_launcher_items_from_dir(directory)?,
            default_launch_client(),
        ))
    }

    pub fn with_launcher_items_and_client(
        launcher_items: Vec<LauncherItem>,
        client: Arc<dyn AppLaunchClient>,
    ) -> Self {
        let launch_worker = LaunchWorker::spawn(client);
        let mut app = Self {
            button_presses: 0,
            cursor_primed: false,
            launcher_items,
            launch_worker,
        };
        let auto_start_ids = app
            .launcher_items
            .iter()
            .filter(|item| item.auto_start)
            .map(|item| item.id.clone())
            .collect::<Vec<_>>();
        for id in auto_start_ids {
            app.request_app_start(&id);
        }
        app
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

    pub fn request_app_start(&mut self, id: &AppId) -> bool {
        let Some(item) = self.launcher_items.iter_mut().find(|item| &item.id == id) else {
            return false;
        };
        if item.launch_state == LaunchState::Starting {
            return false;
        }

        item.launch_state = LaunchState::Starting;
        if let Err(failure) = self.launch_worker.request(id.clone()) {
            item.launch_state = LaunchState::Failed(failure);
        }
        true
    }

    pub fn collect_launch_results(&mut self) {
        loop {
            let completion = match self.launch_worker.try_result() {
                Ok(Some(completion)) => completion,
                Ok(None) => break,
                Err(failure) => {
                    for item in &mut self.launcher_items {
                        if item.launch_state == LaunchState::Starting {
                            item.launch_state = LaunchState::Failed(failure);
                        }
                    }
                    break;
                }
            };
            if let Some(item) = self
                .launcher_items
                .iter_mut()
                .find(|item| item.id == completion.id)
            {
                item.launch_state = match completion.result {
                    Ok(()) => LaunchState::Accepted,
                    Err(failure) => LaunchState::Failed(failure),
                };
            }
        }
    }

    pub fn has_starting_apps(&self) -> bool {
        self.launcher_items
            .iter()
            .any(|item| item.launch_state == LaunchState::Starting)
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
    use crate::LaunchFailure;
    use std::sync::Mutex;

    #[test]
    fn starts_without_confirmed_actions() {
        let app = empty_test_app();

        assert_eq!(app.button_presses(), 0);
        assert_eq!(app.confirmation_text(), INITIAL_CONFIRMATION);
        assert!(!app.cursor_primed());
    }

    #[test]
    fn formats_singular_and_plural_confirmation_text() {
        let mut app = empty_test_app();

        app.register_button_press();
        assert_eq!(app.confirmation_text(), "Control action confirmed 1 time.");

        app.register_button_press();
        assert_eq!(app.confirmation_text(), "Control action confirmed 2 times.");
    }

    #[test]
    fn primes_cursor_once_after_pointer_position_is_known() {
        let mut app = empty_test_app();

        assert!(!app.prime_cursor_if_pointer_known(false));
        assert!(!app.cursor_primed());

        assert!(app.prime_cursor_if_pointer_known(true));
        assert!(!app.prime_cursor_if_pointer_known(true));
        assert!(app.cursor_primed());
    }

    #[test]
    fn starts_with_launcher_items_from_configured_directory() {
        let directory = create_test_dir("configured");
        let app_directory = directory.join("network");
        std::fs::create_dir(&app_directory).expect("app directory should be created");
        std::fs::write(
            app_directory.join("launcher.json"),
            r#"{ "id": "network", "label": "Network" }"#,
        )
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

    struct RecordingClient {
        calls: Arc<Mutex<Vec<String>>>,
        failure: Option<LaunchFailure>,
    }

    impl AppLaunchClient for RecordingClient {
        fn start(&self, id: &AppId) -> Result<(), LaunchFailure> {
            self.calls.lock().unwrap().push(id.as_str().to_owned());
            self.failure.map_or(Ok(()), Err)
        }
    }

    #[test]
    fn auto_starts_selected_apps_in_display_order_and_updates_states() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let items = vec![test_item("audio", true), test_item("network", true)];
        let mut app = SystemControlCenterApp::with_launcher_items_and_client(
            items,
            Arc::new(RecordingClient {
                calls: Arc::clone(&calls),
                failure: None,
            }),
        );

        wait_for_results(&mut app);

        assert_eq!(*calls.lock().unwrap(), ["audio", "network"]);
        assert!(app
            .launcher_items()
            .iter()
            .all(|item| item.launch_state == LaunchState::Accepted));
    }

    #[test]
    fn ignores_duplicate_requests_while_an_app_is_starting() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let mut app = SystemControlCenterApp::with_launcher_items_and_client(
            vec![test_item("network", false)],
            Arc::new(RecordingClient {
                calls: Arc::clone(&calls),
                failure: None,
            }),
        );
        let id = "network".parse().unwrap();

        assert!(app.request_app_start(&id));
        assert!(!app.request_app_start(&id));
        wait_for_results(&mut app);

        assert_eq!(*calls.lock().unwrap(), ["network"]);
        assert!(app.request_app_start(&id));
    }

    #[test]
    fn exposes_classified_client_failures_in_app_state() {
        let mut app = SystemControlCenterApp::with_launcher_items_and_client(
            vec![test_item("network", true)],
            Arc::new(RecordingClient {
                calls: Arc::new(Mutex::new(Vec::new())),
                failure: Some(LaunchFailure::BusUnavailable),
            }),
        );

        wait_for_results(&mut app);

        assert_eq!(
            app.launcher_items()[0].launch_state,
            LaunchState::Failed(LaunchFailure::BusUnavailable)
        );
        assert_eq!(
            app.launcher_items()[0].launch_state.status_text(),
            Some("Bus unavailable")
        );
    }

    fn test_item(id: &str, auto_start: bool) -> LauncherItem {
        LauncherItem {
            id: id.parse().unwrap(),
            label: id.to_owned(),
            short_label: id.chars().take(3).collect(),
            color: (0, 0, 0),
            auto_start,
            source_path: format!("apps/{id}/launcher.json").into(),
            launch_state: LaunchState::Idle,
        }
    }

    fn empty_test_app() -> SystemControlCenterApp {
        SystemControlCenterApp::with_launcher_items_and_client(
            Vec::new(),
            Arc::new(RecordingClient {
                calls: Arc::new(Mutex::new(Vec::new())),
                failure: None,
            }),
        )
    }

    fn wait_for_results(app: &mut SystemControlCenterApp) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
        while app.has_starting_apps() {
            app.collect_launch_results();
            assert!(
                std::time::Instant::now() < deadline,
                "launch result timed out"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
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
