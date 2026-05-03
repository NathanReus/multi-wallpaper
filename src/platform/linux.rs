use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::WallpaperManager;
use crate::error::WallpaperError;
use crate::style::WallpaperStyle;

pub struct LinuxWallpaperManager;

impl WallpaperManager for LinuxWallpaperManager {
    fn new() -> Result<Self, WallpaperError> {
        Err(WallpaperError::Unsupported)
    }

    fn set(
        &self,
        _path: &Path,
        _style: WallpaperStyle,
        _monitor: Option<&str>,
    ) -> Result<(), WallpaperError> {
        Err(WallpaperError::Unsupported)
    }

    fn get(&self, _monitor: Option<&str>) -> Result<Option<PathBuf>, WallpaperError> {
        Err(WallpaperError::Unsupported)
    }

    fn set_style(&self, style: WallpaperStyle) -> Result<(), WallpaperError> {
        Err(WallpaperError::Unsupported)
    }

    fn get_style(&self) -> Result<WallpaperStyle, WallpaperError> {
        Err(WallpaperError::Unsupported)
    }

    fn list_monitors(&self) -> Result<Vec<OsString>, WallpaperError> {
        Err(WallpaperError::Unsupported)
    }
}
