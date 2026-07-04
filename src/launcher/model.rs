use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherItem {
    pub label: String,
    pub short_label: String,
    pub color: (u8, u8, u8),
    pub command: Option<String>,
    pub source_path: PathBuf,
}

pub const DEFAULT_LAUNCHER_ICON_COLOR: (u8, u8, u8) = (39, 124, 236);
