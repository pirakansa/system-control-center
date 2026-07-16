use eframe::egui;
use std::{path::Path, sync::Arc};

use crate::launcher::{
    self, default_launch_client, AppId, AppLaunchClient, LaunchState, LaunchWorker,
    LauncherDefinition, LauncherEntry, LauncherLoadError,
};

pub const APP_ID: &str = "system-control-center";
pub const APP_TITLE: &str = "System Control Center";
pub const STATUS_LABEL: &str = "System control center is running.";
pub const CURSOR_PRIMING_ICON: egui::CursorIcon = egui::CursorIcon::Crosshair;

pub struct SystemControlCenterApp {
    cursor_primed: bool,
    launcher_entries: Vec<LauncherEntry>,
    launch_client: Option<Arc<dyn AppLaunchClient>>,
    launch_worker: Option<LaunchWorker>,
    auto_start_queued: bool,
}

impl SystemControlCenterApp {
    pub fn new() -> Self {
        Self::with_launcher_definitions_and_client(
            launcher::load_default_launcher_items().unwrap_or_default(),
            default_launch_client(),
        )
    }

    pub fn new_with_launcher_apps_dir(
        directory: impl AsRef<Path>,
    ) -> Result<Self, LauncherLoadError> {
        Ok(Self::with_launcher_definitions_and_client(
            launcher::load_launcher_items_from_dir(directory)?,
            default_launch_client(),
        ))
    }

    pub fn with_launcher_definitions_and_client(
        launcher_definitions: Vec<LauncherDefinition>,
        client: Arc<dyn AppLaunchClient>,
    ) -> Self {
        Self {
            cursor_primed: false,
            launcher_entries: launcher_definitions
                .into_iter()
                .map(LauncherEntry::new)
                .collect(),
            launch_client: Some(client),
            launch_worker: None,
            auto_start_queued: false,
        }
    }

    pub(crate) fn queue_auto_start_once(&mut self) {
        if self.auto_start_queued {
            return;
        }
        self.auto_start_queued = true;

        let auto_start_ids = self
            .launcher_entries
            .iter()
            .filter(|entry| entry.definition().auto_start)
            .map(|entry| entry.definition().id.clone())
            .collect::<Vec<_>>();
        for id in auto_start_ids {
            self.request_app_start(&id);
        }
    }

    pub fn cursor_primed(&self) -> bool {
        self.cursor_primed
    }

    pub fn launcher_entries(&self) -> &[LauncherEntry] {
        &self.launcher_entries
    }

    pub fn request_app_start(&mut self, id: &AppId) -> bool {
        let Some(index) = self
            .launcher_entries
            .iter()
            .position(|entry| &entry.definition().id == id)
        else {
            return false;
        };
        if self.launcher_entries[index].launch_state() == LaunchState::Starting {
            return false;
        }

        self.launcher_entries[index].set_launch_state(LaunchState::Starting);
        let result = self.launch_worker().request(id.clone());
        if let Err(failure) = result {
            self.launcher_entries[index].set_launch_state(LaunchState::Failed(failure));
        }
        true
    }

    fn launch_worker(&mut self) -> &LaunchWorker {
        self.launch_worker.get_or_insert_with(|| {
            let client = self
                .launch_client
                .take()
                .expect("launch client should exist before worker creation");
            LaunchWorker::spawn(client)
        })
    }

    pub(crate) fn collect_launch_results(&mut self) {
        let Some(worker) = &self.launch_worker else {
            return;
        };
        loop {
            let completion = match worker.try_result() {
                Ok(Some(completion)) => completion,
                Ok(None) => break,
                Err(failure) => {
                    for entry in &mut self.launcher_entries {
                        if entry.launch_state() == LaunchState::Starting {
                            entry.set_launch_state(LaunchState::Failed(failure));
                        }
                    }
                    break;
                }
            };
            if let Some(entry) = self
                .launcher_entries
                .iter_mut()
                .find(|entry| entry.definition().id == completion.id)
            {
                entry.set_launch_state(match completion.result {
                    Ok(()) => LaunchState::Accepted,
                    Err(failure) => LaunchState::Failed(failure),
                });
            }
        }
    }

    pub(crate) fn has_starting_apps(&self) -> bool {
        self.launcher_entries
            .iter()
            .any(|entry| entry.launch_state() == LaunchState::Starting)
    }

    pub fn prime_cursor_if_pointer_known(&mut self, pointer_known: bool) -> bool {
        if self.cursor_primed || !pointer_known {
            return false;
        }

        self.cursor_primed = true;
        true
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
    use std::{collections::VecDeque, sync::Mutex};

    #[test]
    fn starts_without_priming_the_cursor() {
        let app = empty_test_app();

        assert!(!app.cursor_primed());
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
    fn starts_with_launcher_definitions_from_configured_directory() {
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

        assert_eq!(app.launcher_entries().len(), 1);
        assert_eq!(app.launcher_entries()[0].definition().label, "Network");

        remove_test_dir(directory);
    }

    #[test]
    fn starts_with_empty_launcher_definitions_for_missing_configured_directory() {
        let directory = unique_test_path("missing-configured");

        let app = SystemControlCenterApp::new_with_launcher_apps_dir(directory)
            .expect("missing launcher directory should be allowed");

        assert!(app.launcher_entries().is_empty());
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
        results: Mutex<VecDeque<Result<(), LaunchFailure>>>,
    }

    impl AppLaunchClient for RecordingClient {
        fn start(&self, id: &AppId) -> Result<(), LaunchFailure> {
            self.calls.lock().unwrap().push(id.as_str().to_owned());
            self.results.lock().unwrap().pop_front().unwrap_or(Ok(()))
        }
    }

    #[test]
    fn auto_starts_only_selected_apps_and_continues_after_failure() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let items = vec![
            test_item("audio", true),
            test_item("display", false),
            test_item("network", true),
        ];
        let mut app = SystemControlCenterApp::with_launcher_definitions_and_client(
            items,
            Arc::new(RecordingClient {
                calls: Arc::clone(&calls),
                results: Mutex::new(VecDeque::from([Err(LaunchFailure::JobFailed), Ok(())])),
            }),
        );

        assert!(calls.lock().unwrap().is_empty());
        assert!(app.launch_worker.is_none());
        app.queue_auto_start_once();
        assert!(app.launch_worker.is_some());
        app.queue_auto_start_once();

        wait_for_results(&mut app);

        assert_eq!(*calls.lock().unwrap(), ["audio", "network"]);
        assert_eq!(
            app.launcher_entries()
                .iter()
                .map(LauncherEntry::launch_state)
                .collect::<Vec<_>>(),
            [
                LaunchState::Failed(LaunchFailure::JobFailed),
                LaunchState::Idle,
                LaunchState::Accepted,
            ]
        );
    }

    #[test]
    fn ignores_duplicate_requests_while_an_app_is_starting() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let mut app = SystemControlCenterApp::with_launcher_definitions_and_client(
            vec![test_item("network", false)],
            Arc::new(RecordingClient {
                calls: Arc::clone(&calls),
                results: Mutex::new(VecDeque::new()),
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
        let mut app = SystemControlCenterApp::with_launcher_definitions_and_client(
            vec![test_item("network", true)],
            Arc::new(RecordingClient {
                calls: Arc::new(Mutex::new(Vec::new())),
                results: Mutex::new(VecDeque::from([Err(LaunchFailure::BusUnavailable)])),
            }),
        );

        app.queue_auto_start_once();

        wait_for_results(&mut app);

        assert_eq!(
            app.launcher_entries()[0].launch_state(),
            LaunchState::Failed(LaunchFailure::BusUnavailable)
        );
    }

    fn test_item(id: &str, auto_start: bool) -> LauncherDefinition {
        LauncherDefinition {
            id: id.parse().unwrap(),
            label: id.to_owned(),
            short_label: id.chars().take(3).collect(),
            color: (0, 0, 0),
            auto_start,
        }
    }

    fn empty_test_app() -> SystemControlCenterApp {
        SystemControlCenterApp::with_launcher_definitions_and_client(
            Vec::new(),
            Arc::new(RecordingClient {
                calls: Arc::new(Mutex::new(Vec::new())),
                results: Mutex::new(VecDeque::new()),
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
