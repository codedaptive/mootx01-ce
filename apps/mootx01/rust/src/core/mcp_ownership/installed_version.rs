//! `installed_version`: the installed plugin's manifest version.

use std::path::Path;

use super::installed_entry;

/// Returns the installed plugin manifest version (e.g. `"1.0.15"`) from the
/// first entry for `plugin_id`, or `None` when not installed. Used by
/// `version_skew_advisory` to compare the plugin's declared
/// version against the running binary's version.
pub fn installed_version(plugin_id: &str, home: &Path) -> Option<String> {
    installed_entry(plugin_id, home)?
        .get("version")?
        .as_str()
        .map(str::to_owned)
}
