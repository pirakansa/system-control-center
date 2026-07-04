use eframe::egui;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LauncherItem {
    pub label: &'static str,
    pub short_label: &'static str,
    pub color: (u8, u8, u8),
}

pub const LAUNCHER_TILE_WIDTH: f32 = 96.0;
pub const LAUNCHER_TILE_HEIGHT: f32 = 112.0;
pub const LAUNCHER_GRID_GAP: f32 = 18.0;

pub const LAUNCHER_ITEMS: &[LauncherItem] = &[
    LauncherItem {
        label: "Settings",
        short_label: "SET",
        color: (39, 124, 236),
    },
    LauncherItem {
        label: "Network",
        short_label: "NET",
        color: (0, 150, 136),
    },
    LauncherItem {
        label: "Power",
        short_label: "PWR",
        color: (245, 124, 0),
    },
    LauncherItem {
        label: "Display",
        short_label: "DSP",
        color: (126, 87, 194),
    },
    LauncherItem {
        label: "Storage",
        short_label: "DSK",
        color: (84, 110, 122),
    },
    LauncherItem {
        label: "Security",
        short_label: "SEC",
        color: (198, 40, 40),
    },
    LauncherItem {
        label: "Audio",
        short_label: "AUD",
        color: (0, 121, 107),
    },
    LauncherItem {
        label: "Updates",
        short_label: "UPD",
        color: (67, 160, 71),
    },
];

pub fn launcher_grid_columns(available_width: f32) -> usize {
    let tile_with_gap = LAUNCHER_TILE_WIDTH + LAUNCHER_GRID_GAP;
    let columns = ((available_width + LAUNCHER_GRID_GAP) / tile_with_gap).floor() as usize;

    columns.clamp(1, 6)
}

pub fn launcher_grid_width(columns: usize) -> f32 {
    let columns = columns.clamp(1, 6) as f32;

    LAUNCHER_TILE_WIDTH * columns + LAUNCHER_GRID_GAP * (columns - 1.0)
}

pub(crate) fn show_launcher_grid(ui: &mut egui::Ui) -> Option<LauncherItem> {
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
                        for (index, item) in LAUNCHER_ITEMS.iter().copied().enumerate() {
                            if show_launcher_tile(ui, item).clicked() {
                                activated_item = Some(item);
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

fn launcher_icon_color(item: LauncherItem) -> egui::Color32 {
    let (red, green, blue) = item.color;

    egui::Color32::from_rgb(red, green, blue)
}

fn show_launcher_tile(ui: &mut egui::Ui, item: LauncherItem) -> egui::Response {
    let tile_size = egui::vec2(LAUNCHER_TILE_WIDTH, LAUNCHER_TILE_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(tile_size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact(&response);
        let painter = ui.painter();

        if response.hovered() || response.has_focus() {
            painter.rect_filled(rect, 18.0, visuals.weak_bg_fill);
        }

        let icon_size = 58.0;
        let icon_rect = egui::Rect::from_min_size(
            egui::pos2(rect.center().x - icon_size / 2.0, rect.top() + 8.0),
            egui::vec2(icon_size, icon_size),
        );
        painter.rect_filled(icon_rect, 16.0, launcher_icon_color(item));

        painter.text(
            icon_rect.center(),
            egui::Align2::CENTER_CENTER,
            item.short_label,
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
            item.label,
            egui::FontId::proportional(13.0),
            ui.visuals().text_color(),
        );
    }

    response.on_hover_text(item.label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_launcher_items_for_the_control_center() {
        assert_eq!(LAUNCHER_ITEMS.len(), 8);
        assert_eq!(LAUNCHER_ITEMS[0].label, "Settings");
    }

    #[test]
    fn calculates_launcher_columns_from_available_width() {
        assert_eq!(launcher_grid_columns(80.0), 1);
        assert_eq!(launcher_grid_columns(240.0), 2);
        assert_eq!(launcher_grid_columns(800.0), 6);
    }

    #[test]
    fn calculates_launcher_grid_width_from_columns() {
        assert_eq!(launcher_grid_width(1), LAUNCHER_TILE_WIDTH);
        assert_eq!(
            launcher_grid_width(3),
            LAUNCHER_TILE_WIDTH * 3.0 + LAUNCHER_GRID_GAP * 2.0
        );
        assert_eq!(
            launcher_grid_width(12),
            LAUNCHER_TILE_WIDTH * 6.0 + LAUNCHER_GRID_GAP * 5.0
        );
    }
}
