// storage/configuration_directory_from.rs — the configuration directory rule, inputs passed in.

use super::*;
use std::path::PathBuf;

/// The directory rule with its inputs passed in, for tests.
/// `platform_variable` answers `XDG_DATA_HOME` or `LOCALAPPDATA`.
pub fn configuration_directory_from(
    home: PathBuf,
    platform_variable: impl Fn(&str) -> Option<String>,
) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let base = platform_variable("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Local"));
        base.join(APPLICATION_SUPPORT_FOLDER)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let base = platform_variable("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local").join("share"));
        base.join(UNIX_DATA_FOLDER)
    }
}
