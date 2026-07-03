use eframe::egui;
use std::sync::Arc;

pub mod fonts;

pub const APP_ID: &str = "system-control-center";
pub const APP_TITLE: &str = "System Control Center";
pub const STATUS_LABEL: &str = "System control center is running.";
pub const BUTTON_LABEL: &str = "Confirm control action";
pub const INITIAL_CONFIRMATION: &str = "No control action has been confirmed yet.";
pub const CURSOR_PRIMING_ICON: egui::CursorIcon = egui::CursorIcon::Crosshair;
pub const REQUIRED_MAX_TEXTURE_DIMENSION_2D: u32 = 1920;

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
                    max_texture_dimension_2d: REQUIRED_MAX_TEXTURE_DIMENSION_2D,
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
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading(APP_TITLE);
            ui.label(STATUS_LABEL);

            if ui.button(BUTTON_LABEL).clicked() {
                self.register_button_press();
            }

            ui.label(self.confirmation_text());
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
