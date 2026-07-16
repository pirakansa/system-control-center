pub mod fonts;

mod app;
mod config;
mod launcher;
mod native;
mod responsive;
mod view;

pub use app::{
    SystemControlCenterApp, APP_ID, APP_TITLE, BUTTON_LABEL, CURSOR_PRIMING_ICON,
    INITIAL_CONFIRMATION, STATUS_LABEL,
};
pub use config::{
    load_startup_config_from_args, parse_startup_args, StartupArgs, StartupArgumentError,
    StartupConfig, StartupConfigError,
};
pub use launcher::{
    default_launch_client, default_launcher_apps_dir, launcher_grid_columns, launcher_grid_width,
    load_default_launcher_items, load_launcher_item_from_file, load_launcher_items_from_dir,
    parse_launcher_item_json, AppId, AppIdError, AppLaunchClient, LaunchFailure, LaunchResult,
    LaunchState, LaunchWorker, LauncherItem, LauncherItemParseError, LauncherLoadError,
    StdoutLaunchClient, DEFAULT_LAUNCHER_APPS_DIR, DEFAULT_LAUNCHER_ICON_COLOR, LAUNCHER_FILE_NAME,
    LAUNCHER_GRID_GAP, LAUNCHER_ICON_SIZE, LAUNCHER_TILE_HEIGHT, LAUNCHER_TILE_WIDTH,
    MAX_APP_ID_LENGTH, SYSTEMD_JOB_TIMEOUT_SECONDS, SYSTEMD_START_MODE,
};
pub use native::native_options;
pub use responsive::{
    classify_responsive_size, ResponsiveSizeClass, LARGE_UI_SCALE, MEDIUM_MAX_SHORT_SIDE_PX,
    MEDIUM_UI_SCALE, SMALL_MAX_SHORT_SIDE_PX, SMALL_UI_SCALE,
};
pub use view::{display_area_width, DISPLAY_AREA_INNER_PADDING, DISPLAY_AREA_SIDE_PADDING};
