use eframe::egui;

use crate::{APP_ID, APP_TITLE};

const INITIAL_WINDOW_SIZE: [f32; 2] = [640.0, 480.0];

pub fn native_options(fullscreen: bool) -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_TITLE)
            .with_app_id(APP_ID)
            .with_inner_size(INITIAL_WINDOW_SIZE)
            .with_fullscreen(fullscreen),
        ..Default::default()
    }
}
