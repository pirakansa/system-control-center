use eframe::egui;

use crate::{APP_ID, APP_TITLE};

pub fn native_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_TITLE)
            .with_app_id(APP_ID)
            .with_inner_size([600.0, 400.0]),
        ..Default::default()
    }
}
