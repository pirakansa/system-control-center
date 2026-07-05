#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use system_control_center::{
    fonts, load_startup_config_from_args, native_options, LauncherLoadError, StartupConfigError,
    SystemControlCenterApp, APP_TITLE,
};
use thiserror::Error;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), StartupError> {
    let config = load_startup_config_from_args(env::args_os().skip(1))?;
    let app = SystemControlCenterApp::new_with_launcher_apps_dir(config.launcher_apps_dir())?;

    eframe::run_native(
        APP_TITLE,
        native_options(config.fullscreen()),
        Box::new(move |cc| {
            fonts::install_fonts(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )?;

    Ok(())
}

#[derive(Debug, Error)]
enum StartupError {
    #[error(transparent)]
    Config(#[from] StartupConfigError),
    #[error(transparent)]
    Launcher(#[from] LauncherLoadError),
    #[error("failed to start native app: {0}")]
    Native(#[from] eframe::Error),
}
