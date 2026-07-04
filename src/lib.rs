use eframe::egui;
use std::sync::Arc;

pub mod fonts;

pub const APP_ID: &str = "system-control-center";
pub const APP_TITLE: &str = "System Control Center";
pub const STATUS_LABEL: &str = "System control center is running.";
pub const BUTTON_LABEL: &str = "Confirm control action";
pub const INITIAL_CONFIRMATION: &str = "No control action has been confirmed yet.";
pub const CURSOR_PRIMING_ICON: egui::CursorIcon = egui::CursorIcon::Crosshair;
pub const LAUNCHER_TILE_WIDTH: f32 = 96.0;
pub const LAUNCHER_TILE_HEIGHT: f32 = 112.0;
pub const LAUNCHER_GRID_GAP: f32 = 18.0;
pub const SMALL_MAX_SHORT_SIDE_PX: f32 = 720.0;
pub const MEDIUM_MAX_SHORT_SIDE_PX: f32 = 1440.0;
pub const SMALL_UI_SCALE: f32 = 0.7;
pub const MEDIUM_UI_SCALE: f32 = 1.0;
pub const LARGE_UI_SCALE: f32 = 1.8;
pub const DISPLAY_AREA_SIDE_PADDING: f32 = 24.0;
pub const DISPLAY_AREA_INNER_PADDING: i8 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LauncherItem {
    pub label: &'static str,
    pub short_label: &'static str,
    pub color: (u8, u8, u8),
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponsiveSizeClass {
    Small,
    Medium,
    Large,
}

impl ResponsiveSizeClass {
    pub fn ui_scale(self) -> f32 {
        match self {
            Self::Small => SMALL_UI_SCALE,
            Self::Medium => MEDIUM_UI_SCALE,
            Self::Large => LARGE_UI_SCALE,
        }
    }
}

#[derive(Debug, Default)]
pub struct SystemControlCenterApp {
    button_presses: u32,
    cursor_primed: bool,
}

impl SystemControlCenterApp {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn button_presses(&self) -> u32 {
        self.button_presses
    }

    pub fn cursor_primed(&self) -> bool {
        self.cursor_primed
    }

    pub fn register_button_press(&mut self) {
        self.button_presses += 1;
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

pub fn classify_responsive_size(width_px: f32, height_px: f32) -> ResponsiveSizeClass {
    let short_side = width_px.min(height_px);

    if short_side <= SMALL_MAX_SHORT_SIDE_PX {
        ResponsiveSizeClass::Small
    } else if short_side <= MEDIUM_MAX_SHORT_SIDE_PX {
        ResponsiveSizeClass::Medium
    } else {
        ResponsiveSizeClass::Large
    }
}

pub fn supported_max_texture_dimension_2d(adapter_limits: &eframe::wgpu::Limits) -> u32 {
    adapter_limits.max_texture_dimension_2d
}

pub fn launcher_grid_columns(available_width: f32) -> usize {
    let tile_with_gap = LAUNCHER_TILE_WIDTH + LAUNCHER_GRID_GAP;
    let columns = ((available_width + LAUNCHER_GRID_GAP) / tile_with_gap).floor() as usize;

    columns.clamp(1, 6)
}

pub fn launcher_grid_width(columns: usize) -> f32 {
    let columns = columns.clamp(1, 6) as f32;

    LAUNCHER_TILE_WIDTH * columns + LAUNCHER_GRID_GAP * (columns - 1.0)
}

pub fn display_area_width(available_width: f32, max_content_width: f32) -> f32 {
    let padded_width = (available_width - DISPLAY_AREA_SIDE_PADDING * 2.0).max(0.0);

    padded_width.min(max_content_width)
}

fn viewport_responsive_metrics(ctx: &egui::Context) -> (f32, f32) {
    let (physical_size, native_pixels_per_point) = ctx.input(|input| {
        let viewport = input.viewport();
        let logical_size = input.content_rect().size();

        (
            logical_size * input.pixels_per_point(),
            viewport.native_pixels_per_point.unwrap_or(1.0),
        )
    });
    let size_class = classify_responsive_size(physical_size.x, physical_size.y);
    let target_scale = size_class.ui_scale();
    let target_pixels_per_point = native_pixels_per_point * target_scale;
    let max_content_width = physical_size.x.min(physical_size.y) / target_pixels_per_point;

    (target_scale, max_content_width)
}

fn apply_responsive_scale(ctx: &egui::Context, target_scale: f32) {
    if (ctx.zoom_factor() - target_scale).abs() > f32::EPSILON {
        ctx.set_zoom_factor(target_scale);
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

fn show_launcher_grid(ui: &mut egui::Ui) -> Option<LauncherItem> {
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

pub fn native_options() -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_TITLE)
            .with_app_id(APP_ID)
            .with_inner_size([600.0, 400.0]),
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: wgpu_options_with_texture_limit(),
        ..Default::default()
    }
}

fn wgpu_options_with_texture_limit() -> eframe::WgpuConfiguration {
    let mut config = eframe::WgpuConfiguration::default()
        .with_surface_config(eframe::SurfaceConfig::LOW_LATENCY);

    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut config.wgpu_setup {
        setup.device_descriptor = Arc::new(|adapter| {
            let base_limits = if adapter.get_info().backend == eframe::wgpu::Backend::Gl {
                eframe::wgpu::Limits::downlevel_webgl2_defaults()
            } else {
                eframe::wgpu::Limits::default()
            };

            eframe::wgpu::DeviceDescriptor {
                label: Some("egui wgpu device"),
                required_limits: eframe::wgpu::Limits {
                    max_texture_dimension_2d: supported_max_texture_dimension_2d(&adapter.limits()),
                    ..base_limits
                },
                ..Default::default()
            }
        });
    }

    config
}

impl eframe::App for SystemControlCenterApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let (target_scale, max_content_width) = viewport_responsive_metrics(ui.ctx());
        apply_responsive_scale(ui.ctx(), target_scale);

        egui::CentralPanel::default().show(ui, |ui| {
            show_display_area(ui, max_content_width, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading(APP_TITLE);
                    ui.label(STATUS_LABEL);
                    ui.add_space(22.0);
                });

                if show_launcher_grid(ui).is_some() {
                    self.register_button_press();
                }

                ui.add_space(12.0);
                ui.vertical_centered(|ui| {
                    ui.label(self.confirmation_text());
                });
            });
        });

        let ctx = ui.ctx();
        let pointer_known = ctx.input(|input| input.pointer.latest_pos().is_some());
        if self.prime_cursor_if_pointer_known(pointer_known) {
            // Work around winit 0.30.13 on unmanaged X11 sessions: its X11
            // cursor cache starts at Default without applying it to the window.
            ctx.set_cursor_icon(CURSOR_PRIMING_ICON);
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_landscape_resolutions_by_short_side() {
        assert_eq!(
            classify_responsive_size(1280.0, 720.0),
            ResponsiveSizeClass::Small
        );
        assert_eq!(
            classify_responsive_size(1920.0, 1080.0),
            ResponsiveSizeClass::Medium
        );
        assert_eq!(
            classify_responsive_size(3840.0, 2160.0),
            ResponsiveSizeClass::Large
        );
    }

    #[test]
    fn classifies_portrait_resolutions_the_same_as_landscape() {
        assert_eq!(
            classify_responsive_size(720.0, 1280.0),
            ResponsiveSizeClass::Small
        );
        assert_eq!(
            classify_responsive_size(1440.0, 2560.0),
            ResponsiveSizeClass::Medium
        );
        assert_eq!(
            classify_responsive_size(2160.0, 3840.0),
            ResponsiveSizeClass::Large
        );
    }

    #[test]
    fn keeps_ultrawide_displays_in_their_vertical_size_class() {
        assert_eq!(
            classify_responsive_size(3440.0, 1440.0),
            ResponsiveSizeClass::Medium
        );
        assert_eq!(
            classify_responsive_size(5120.0, 1440.0),
            ResponsiveSizeClass::Medium
        );
    }

    #[test]
    fn maps_size_classes_to_requested_ui_scales() {
        assert_eq!(ResponsiveSizeClass::Small.ui_scale(), SMALL_UI_SCALE);
        assert_eq!(ResponsiveSizeClass::Medium.ui_scale(), MEDIUM_UI_SCALE);
        assert_eq!(ResponsiveSizeClass::Large.ui_scale(), LARGE_UI_SCALE);
    }

    #[test]
    fn uses_the_texture_dimension_supported_by_the_adapter() {
        let adapter_limits = eframe::wgpu::Limits {
            max_texture_dimension_2d: 8192,
            ..Default::default()
        };

        assert_eq!(
            supported_max_texture_dimension_2d(&adapter_limits),
            adapter_limits.max_texture_dimension_2d
        );
    }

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
