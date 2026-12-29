// settings/load.rs — load the product settings from the configuration directory.

use super::{load_from_file, ProductSettings, FILE_NAME};
use std::path::Path;

/// Load settings from `<config_dir>/config.json`.
///
/// Never a fatal error. A missing or unreadable file, empty or whitespace-only
/// text, content that does not parse as JSON, and content the readability rule
/// refuses (`config_json::is_readable`: a byte-order mark, a repeated key, a
/// trailing comma, a number past the bounds, UTF-16, a control byte, nesting
/// past 64) all give the `Default` values. Absent keys follow their field:
/// optional strings are `None`, integer fields take their defaults, and the
/// catalog takes `DEFAULT_MODELS_RELEASE_CATALOG`. Unknown JSON keys are
/// silently ignored.
///
/// A symbolic `config.json` is read through the link as the kernel does, so a chain
/// the kernel refuses to read through reads as missing and `load` returns defaults.
pub fn load(config_dir: &Path) -> ProductSettings {
    load_from_file(config_dir, FILE_NAME)
}
