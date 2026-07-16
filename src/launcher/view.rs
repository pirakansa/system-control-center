use eframe::egui;

use super::{
    launcher_grid_columns, launcher_grid_width, AppId, LaunchFailure, LaunchState,
    LauncherDefinition, LauncherEntry, LAUNCHER_GRID_GAP, LAUNCHER_ICON_SIZE, LAUNCHER_TILE_HEIGHT,
    LAUNCHER_TILE_WIDTH,
};

pub(crate) fn show_launcher_grid(ui: &mut egui::Ui, entries: &[LauncherEntry]) -> Option<AppId> {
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
                        for (index, entry) in entries.iter().enumerate() {
                            if show_launcher_tile(ui, entry).clicked() {
                                activated_item = Some(entry.definition().id.clone());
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

fn launcher_icon_color(definition: &LauncherDefinition) -> egui::Color32 {
    let (red, green, blue) = definition.color;

    egui::Color32::from_rgb(red, green, blue)
}

fn show_launcher_tile(ui: &mut egui::Ui, entry: &LauncherEntry) -> egui::Response {
    let definition = entry.definition();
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
        painter.rect_filled(icon_rect, 16.0, launcher_icon_color(definition));

        painter.text(
            icon_rect.center(),
            egui::Align2::CENTER_CENTER,
            &definition.short_label,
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
            &definition.label,
            egui::FontId::proportional(13.0),
            ui.visuals().text_color(),
        );

        if let Some(status) = launch_status_text(entry.launch_state()) {
            let status_color = match entry.launch_state() {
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

fn launch_status_text(state: LaunchState) -> Option<&'static str> {
    match state {
        LaunchState::Idle => None,
        LaunchState::Starting => Some("Starting"),
        LaunchState::Accepted => Some("Started"),
        LaunchState::Failed(failure) => Some(launch_failure_text(failure)),
    }
}

fn launch_failure_text(failure: LaunchFailure) -> &'static str {
    match failure {
        LaunchFailure::BusUnavailable => "Bus unavailable",
        LaunchFailure::RequestRejected => "Request rejected",
        LaunchFailure::UnitUnavailable => "Service unavailable",
        LaunchFailure::JobFailed => "Start failed",
        LaunchFailure::TimedOut => "Start timed out",
        LaunchFailure::WorkerUnavailable => "Starter unavailable",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_launch_states_to_tile_status_text() {
        assert_eq!(launch_status_text(LaunchState::Idle), None);
        assert_eq!(launch_status_text(LaunchState::Starting), Some("Starting"));
        assert_eq!(launch_status_text(LaunchState::Accepted), Some("Started"));
    }

    #[test]
    fn maps_launch_failures_to_classified_tile_status_text() {
        for (failure, expected) in [
            (LaunchFailure::BusUnavailable, "Bus unavailable"),
            (LaunchFailure::RequestRejected, "Request rejected"),
            (LaunchFailure::UnitUnavailable, "Service unavailable"),
            (LaunchFailure::JobFailed, "Start failed"),
            (LaunchFailure::TimedOut, "Start timed out"),
            (LaunchFailure::WorkerUnavailable, "Starter unavailable"),
        ] {
            assert_eq!(
                launch_status_text(LaunchState::Failed(failure)),
                Some(expected)
            );
        }
    }
}
