use eframe::egui;

use super::{
    launcher_grid_columns, launcher_grid_width, AppId, LaunchState, LauncherItem,
    LAUNCHER_GRID_GAP, LAUNCHER_ICON_SIZE, LAUNCHER_TILE_HEIGHT, LAUNCHER_TILE_WIDTH,
};

pub(crate) fn show_launcher_grid(ui: &mut egui::Ui, items: &[LauncherItem]) -> Option<AppId> {
    let columns = launcher_grid_columns(ui.available_width());
    let mut activated_item = None;

    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(launcher_grid_width(columns), 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::Grid::new("app_launcher_grid")
                    .num_columns(columns)
                    .spacing(egui::vec2(LAUNCHER_GRID_GAP, 22.0))
                    .show(ui, |ui| {
                        for (index, item) in items.iter().enumerate() {
                            if show_launcher_tile(ui, item).clicked() {
                                activated_item = Some(item.id.clone());
                            }

                            if (index + 1) % columns == 0 {
                                ui.end_row();
                            }
                        }
                    });
            },
        );
    });

    activated_item
}

fn launcher_icon_color(item: &LauncherItem) -> egui::Color32 {
    let (red, green, blue) = item.color;

    egui::Color32::from_rgb(red, green, blue)
}

fn show_launcher_tile(ui: &mut egui::Ui, item: &LauncherItem) -> egui::Response {
    let tile_size = egui::vec2(LAUNCHER_TILE_WIDTH, LAUNCHER_TILE_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(tile_size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let painter = ui.painter();

        if response.hovered() || response.has_focus() {
            painter.rect_filled(rect, 18.0, visuals.weak_bg_fill);
        }

        let icon_rect = egui::Rect::from_min_size(
            egui::pos2(rect.center().x - LAUNCHER_ICON_SIZE / 2.0, rect.top() + 8.0),
            egui::vec2(LAUNCHER_ICON_SIZE, LAUNCHER_ICON_SIZE),
        );
        painter.rect_filled(icon_rect, 16.0, launcher_icon_color(item));

        painter.text(
            icon_rect.center(),
            egui::Align2::CENTER_CENTER,
            &item.short_label,
            egui::FontId::proportional(17.0),
            egui::Color32::WHITE,
        );

        let label_rect = egui::Rect::from_min_size(
            egui::pos2(rect.left(), icon_rect.bottom() + 8.0),
            egui::vec2(rect.width(), 34.0),
        );
        painter.text(
            label_rect.center_top(),
            egui::Align2::CENTER_TOP,
            &item.label,
            egui::FontId::proportional(13.0),
            ui.visuals().text_color(),
        );

        if let Some(status) = item.launch_state.status_text() {
            let status_color = match item.launch_state {
                LaunchState::Failed(_) => ui.visuals().error_fg_color,
                LaunchState::Accepted => egui::Color32::from_rgb(30, 140, 70),
                LaunchState::Idle | LaunchState::Starting => ui.visuals().weak_text_color(),
            };
            painter.text(
                label_rect.center_bottom(),
                egui::Align2::CENTER_BOTTOM,
                status,
                egui::FontId::proportional(10.0),
                status_color,
            );
        }
    }

    response
}
