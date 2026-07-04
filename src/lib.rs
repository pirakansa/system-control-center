use eframe::egui;
use std::sync::Arc;

pub mod fonts;

pub const APP_ID: &str = "system-control-center";
pub const APP_TITLE: &str = "System Control Center";
pub const STATUS_LABEL: &str = "System control center is running.";
pub const BUTTON_LABEL: &str = "Confirm control action";
pub const INITIAL_CONFIRMATION: &str = "No control action has been confirmed yet.";
pub const CURSOR_PRIMING_ICON: egui::CursorIcon = egui::CursorIcon::Crosshair;
pub const SMALL_MAX_SHORT_SIDE_PX: f32 = 720.0;
pub const MEDIUM_MAX_SHORT_SIDE_PX: f32 = 1440.0;
pub const SMALL_UI_SCALE: f32 = 0.7;
pub const MEDIUM_UI_SCALE: f32 = 1.0;
pub const LARGE_UI_SCALE: f32 = 1.8;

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

fn show_centered_content(
    ui: &mut egui::Ui,
    max_content_width: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let available_size = ui.available_size();
    let content_width = available_size.x.min(max_content_width);

    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(content_width, available_size.y),
            egui::Layout::top_down(egui::Align::Min),
            add_contents,
        );
    });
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
            show_centered_content(ui, max_content_width, |ui| {
                ui.heading(APP_TITLE);
                ui.label(STATUS_LABEL);

                if ui.button(BUTTON_LABEL).clicked() {
                    self.register_button_press();
                }

                ui.label(self.confirmation_text());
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
}
