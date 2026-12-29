// storage/configuration_directory.rs — the configuration directory, read from the environment.

use super::{configuration_directory_from, process_home};
use std::path::PathBuf;

/// The configuration directory: where `estatecatalog.json` lives, fixed
/// for the life of the install and never passed, stored or moved.
///
/// - Non-Windows targets, macOS included:
///   `${XDG_DATA_HOME:-<home>/.local/share}/mootx01`
/// - Windows: `%LOCALAPPDATA%\com.mootx01.ce` (`<home>\AppData\Local`
///   when `LOCALAPPDATA` is unset)
///
/// Only the platform base directory variables are read; an empty value
/// counts as unset, and no product environment value selects the directory.
pub fn configuration_directory() -> PathBuf {
    configuration_directory_from(process_home(), |name| {
        std::env::var(name).ok().filter(|value| !value.is_empty())
    })
}
