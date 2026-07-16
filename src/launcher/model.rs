use std::{fmt, path::PathBuf, str::FromStr};

use thiserror::Error;

pub const DEFAULT_LAUNCHER_ICON_COLOR: (u8, u8, u8) = (39, 124, 236);
pub const MAX_APP_ID_LENGTH: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AppId(String);

impl AppId {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn systemd_unit_name(&self) -> String {
        format!("scc-app@{}.service", self.0)
    }
}

impl fmt::Display for AppId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for AppId {
    type Err = AppIdError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let bytes = value.as_bytes();
        if bytes.is_empty() || bytes.len() > MAX_APP_ID_LENGTH {
            return Err(AppIdError);
        }

        let first_is_valid = bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit();
        let remaining_are_valid = bytes[1..].iter().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        });

        if !first_is_valid || !remaining_are_valid {
            return Err(AppIdError);
        }

        Ok(Self(value.to_owned()))
    }
}

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
#[error("invalid launcher app ID")]
pub struct AppIdError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaunchFailure {
    BusUnavailable,
    RequestRejected,
    UnitUnavailable,
    JobFailed,
    TimedOut,
    WorkerUnavailable,
}

impl LaunchFailure {
    pub fn message(self) -> &'static str {
        match self {
            Self::BusUnavailable => "Bus unavailable",
            Self::RequestRejected => "Request rejected",
            Self::UnitUnavailable => "Service unavailable",
            Self::JobFailed => "Start failed",
            Self::TimedOut => "Start timed out",
            Self::WorkerUnavailable => "Starter unavailable",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LaunchState {
    #[default]
    Idle,
    Starting,
    Accepted,
    Failed(LaunchFailure),
}

impl LaunchState {
    pub fn status_text(self) -> Option<&'static str> {
        match self {
            Self::Idle => None,
            Self::Starting => Some("Starting"),
            Self::Accepted => Some("Started"),
            Self::Failed(failure) => Some(failure.message()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherDefinition {
    pub id: AppId,
    pub label: String,
    pub short_label: String,
    pub color: (u8, u8, u8),
    pub auto_start: bool,
    pub source_path: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherEntry {
    definition: LauncherDefinition,
    launch_state: LaunchState,
}

impl LauncherEntry {
    pub fn new(definition: LauncherDefinition) -> Self {
        Self {
            definition,
            launch_state: LaunchState::Idle,
        }
    }

    pub fn definition(&self) -> &LauncherDefinition {
        &self.definition
    }

    pub fn launch_state(&self) -> LaunchState {
        self.launch_state
    }

    pub(crate) fn set_launch_state(&mut self, launch_state: LaunchState) {
        self.launch_state = launch_state;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_app_ids_and_builds_fixed_unit_name() {
        let id = "network_2-test".parse::<AppId>().expect("ID should parse");

        assert_eq!(id.systemd_unit_name(), "scc-app@network_2-test.service");
    }

    #[test]
    fn accepts_id_length_boundaries() {
        assert!("a".parse::<AppId>().is_ok());
        assert!("a".repeat(MAX_APP_ID_LENGTH).parse::<AppId>().is_ok());
    }

    #[test]
    fn rejects_invalid_app_ids() {
        for value in [
            "",
            &"a".repeat(MAX_APP_ID_LENGTH + 1),
            "-network",
            "_network",
            "Network",
            "net/work",
            "net.work",
            "net@work",
            "net work",
            "net%work",
            "network%I",
            "ネットワーク",
        ] {
            assert!(
                value.parse::<AppId>().is_err(),
                "accepted invalid ID {value:?}"
            );
        }
    }
}
