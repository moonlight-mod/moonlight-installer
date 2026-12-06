use std::path::Path;

#[derive(thiserror::Error, serde::Serialize, serde::Deserialize, Debug)]
pub enum MoonlightError {
    #[error("failed to get windows file lock: {0}")]
    WindowsFileLock(String),
    #[error("failed to get macos file permission: {0}")]
    MacOSNoPermission(String),
    #[error("network request failed: {0}")]
    NetworkFailed(String),
    #[error("unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, MoonlightError>;

impl MoonlightError {
    #[must_use]
    pub fn from_io_with_path(value: std::io::Error, path: &Path) -> Self {
        let message = format!("{value}: {}", path.display());
        Self::from_io_message(value.raw_os_error(), message)
    }

    fn from_io_message(raw_os_error: Option<i32>, message: String) -> Self {
        match (raw_os_error, std::env::consts::OS) {
            (Some(32), "windows") => Self::WindowsFileLock(message),
            (Some(1), "macos") => Self::MacOSNoPermission(message),
            _ => Self::Unknown(message),
        }
    }
}

impl From<std::io::Error> for MoonlightError {
    fn from(value: std::io::Error) -> Self {
        Self::from_io_message(value.raw_os_error(), value.to_string())
    }
}

impl From<Box<dyn std::error::Error>> for MoonlightError {
    fn from(value: Box<dyn std::error::Error>) -> Self {
        Self::Unknown(value.to_string())
    }
}

impl From<reqwest::Error> for MoonlightError {
    fn from(value: reqwest::Error) -> Self {
        Self::NetworkFailed(value.to_string())
    }
}
