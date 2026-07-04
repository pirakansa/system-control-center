pub mod fonts;

mod app;
mod launcher;
mod native;
mod responsive;
mod view;

pub use app::{
    SystemControlCenterApp, APP_ID, APP_TITLE, BUTTON_LABEL, CURSOR_PRIMING_ICON,
    INITIAL_CONFIRMATION, STATUS_LABEL,
};
pub use launcher::{
    launcher_grid_columns, launcher_grid_width, LauncherItem, LAUNCHER_GRID_GAP, LAUNCHER_ITEMS,
    LAUNCHER_TILE_HEIGHT, LAUNCHER_TILE_WIDTH,
};
pub use native::{native_options, supported_max_texture_dimension_2d};
pub use responsive::{
    classify_responsive_size, ResponsiveSizeClass, LARGE_UI_SCALE, MEDIUM_MAX_SHORT_SIDE_PX,
    MEDIUM_UI_SCALE, SMALL_MAX_SHORT_SIDE_PX, SMALL_UI_SCALE,
};
pub use view::{display_area_width, DISPLAY_AREA_INNER_PADDING, DISPLAY_AREA_SIDE_PADDING};
