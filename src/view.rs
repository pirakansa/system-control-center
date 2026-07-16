use eframe::egui;

use crate::{
    launcher, responsive, SystemControlCenterApp, APP_TITLE, CURSOR_PRIMING_ICON, STATUS_LABEL,
};

pub const DISPLAY_AREA_SIDE_PADDING: f32 = 24.0;
pub const DISPLAY_AREA_INNER_PADDING: i8 = 24;

pub fn display_area_width(available_width: f32, max_content_width: f32) -> f32 {
    let padded_width = (available_width - DISPLAY_AREA_SIDE_PADDING * 2.0).max(0.0);

    padded_width.min(max_content_width)
}

pub(crate) fn show_control_center(app: &mut SystemControlCenterApp, ui: &mut egui::Ui) {
    app.queue_auto_start_once();
    app.collect_launch_results();
    let (target_scale, max_content_width) = responsive::viewport_responsive_metrics(ui.ctx());
    responsive::apply_responsive_scale(ui.ctx(), target_scale);

    egui::CentralPanel::default().show(ui, |ui| {
        show_display_area(ui, max_content_width, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading(APP_TITLE);
                ui.label(STATUS_LABEL);
                ui.add_space(22.0);
            });

            if let Some(id) = launcher::show_launcher_grid(ui, app.launcher_entries()) {
                app.request_app_start(&id);
            }
        });
    });

    prime_cursor_when_pointer_is_ready(app, ui.ctx());
    if app.has_starting_apps() {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(50));
    }
}

fn show_display_area(
    ui: &mut egui::Ui,
    max_content_width: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let available_size = ui.available_size();
    let content_width = display_area_width(available_size.x, max_content_width);

    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(content_width, available_size.y),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::Frame::NONE
                    .inner_margin(egui::Margin::same(DISPLAY_AREA_INNER_PADDING))
                    .show(ui, add_contents);
            },
        );
    });
}

fn prime_cursor_when_pointer_is_ready(app: &mut SystemControlCenterApp, ctx: &egui::Context) {
    let pointer_known = ctx.input(|input| input.pointer.latest_pos().is_some());
    if app.prime_cursor_if_pointer_known(pointer_known) {
        // Work around winit 0.30.13 on unmanaged X11 sessions: its X11
        // cursor cache starts at Default without applying it to the window.
        ctx.set_cursor_icon(CURSOR_PRIMING_ICON);
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserves_side_padding_before_sizing_the_display_area() {
        assert_eq!(display_area_width(600.0, 400.0), 400.0);
        assert_eq!(
            display_area_width(320.0, 400.0),
            320.0 - DISPLAY_AREA_SIDE_PADDING * 2.0
        );
        assert_eq!(display_area_width(20.0, 400.0), 0.0);
    }
}
