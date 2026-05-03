use thiserror::Error;

/// Unified error type for all wallpaper operations.
#[derive(Debug, Error)]
pub enum WallpaperError {
    /// An error coming from the underlying OS layer (e.g., Win32 COM).
    #[error("OS operation failed: {0}")]
    Os(String),

    /// A standard I/O error (e.g., when a file does not exist).
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// The requested feature is not available on the current platform.
    #[error("Feature not supported on this platform")]
    Unsupported,

    /// The supplied monitor identifier is invalid.
    #[error("Invalid monitor ID: {0}")]
    InvalidMonitor(String),

    /// An unknown wallpaper positioning value was returned by the OS.
    #[error("Unknown desktop wallpaper position returned: {0:?}")]
    UnknownWallpaperPosition(String),
}

// Allow automatic conversion from windows::core::Error on Windows.
#[cfg(target_os = "windows")]
impl From<windows::core::Error> for WallpaperError {
    fn from(err: windows::core::Error) -> Self {
        WallpaperError::Os(err.to_string())
    }
}
