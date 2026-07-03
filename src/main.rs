#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use system_control_center::{fonts, native_options, SystemControlCenterApp, APP_TITLE};

fn main() -> eframe::Result<()> {
    eframe::run_native(
        APP_TITLE,
        native_options(),
        Box::new(|cc| {
            fonts::install_fonts(&cc.egui_ctx);
            Ok(Box::new(SystemControlCenterApp::new()))
        }),
    )
}
