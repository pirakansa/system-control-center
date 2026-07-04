use std::sync::Arc;

use eframe::egui;

use crate::{APP_ID, APP_TITLE};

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

pub fn supported_max_texture_dimension_2d(adapter_limits: &eframe::wgpu::Limits) -> u32 {
    adapter_limits.max_texture_dimension_2d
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

#[cfg(test)]
mod tests {
    use super::*;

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
