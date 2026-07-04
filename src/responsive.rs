use eframe::egui;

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

pub(crate) fn viewport_responsive_metrics(ctx: &egui::Context) -> (f32, f32) {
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

pub(crate) fn apply_responsive_scale(ctx: &egui::Context, target_scale: f32) {
    if (ctx.zoom_factor() - target_scale).abs() > f32::EPSILON {
        ctx.set_zoom_factor(target_scale);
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
}
