// The legacy Windows base directory rule with its inputs passed in.

use std::path::PathBuf;

use super::LEGACY_WINDOWS_BASE_FOLDER;

/// The old base directory rule with its inputs passed in, for tests and for
/// the Windows resolver `legacy_windows_base_directory`. Always computes the Windows path
/// (`%LOCALAPPDATA%\MOOTx01`, falling back to `<home>\AppData\Local` when
/// `LOCALAPPDATA` is unset) so the rule can be pinned on any host;
/// `legacy_windows_base_directory` is what decides whether it applies.
/// `platform_variable` answers `LOCALAPPDATA`.
pub fn legacy_windows_base_directory_from(
    home: PathBuf,
    platform_variable: impl Fn(&str) -> Option<String>,
) -> PathBuf {
    let base = platform_variable("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join("AppData").join("Local"));
    base.join(LEGACY_WINDOWS_BASE_FOLDER)
}
