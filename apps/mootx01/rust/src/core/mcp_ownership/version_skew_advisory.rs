//! `version_skew_advisory`: the plugin/binary version skew line, direction-aware.

use std::path::Path;

use super::compare_version_components::compare_version_components;
use super::installed_version;

/// at daemon startup (and in `moot_estate_ping` /
/// `moot_estate_status`), when a plugin is detected, compare the plugin
/// manifest version against the binary version and report skew. The two ports keep this
/// logic in sync by hand. Returns `None` when the plugin is not installed or its
/// version matches `binary_version` exactly (no skew to report).
///
/// Direction-aware: the remedy depends on which side is newer.
/// - Binary newer than plugin: plugin bundle is stale → suggest `mootx01 install`
///   or `claude plugin update mootx01@mootx01`.
/// - Plugin newer than binary: binary is stale → suggest `mootx01 upgrade`.
pub fn version_skew_advisory(plugin_id: &str, binary_version: &str, home: &Path) -> Option<String> {
    let plugin_version = installed_version(plugin_id, home)?;
    if plugin_version == binary_version {
        return None;
    }
    if version_greater_than(binary_version, &plugin_version) {
        // Binary is ahead of the plugin — the plugin bundle needs refreshing.
        // `mootx01 install` rewrites it; `claude plugin update mootx01@mootx01` also works.
        Some(format!(
            "binary {binary_version} is newer than plugin {plugin_version} — refresh the plugin with `mootx01 install` or `claude plugin update mootx01@mootx01`"
        ))
    } else {
        // Plugin is ahead of the binary — the binary needs upgrading.
        Some(format!(
            "plugin {plugin_version} expects binary ≥ {plugin_version}; binary is {binary_version} — run `mootx01 upgrade`"
        ))
    }
}

/// Compare two semver strings numerically, component by component.
///
/// Returns `true` when `a > b`. Splits on '.' and compares each component as
/// an integer so "1.0.10" > "1.0.9" (string comparison disagrees). Missing
/// trailing components are treated as 0. Returns `false` on parse failure or
/// equality. Mirrors Swift `VersionSkewAdvisory.versionGreaterThan`.
fn version_greater_than(a: &str, b: &str) -> bool {
    // Parse each component by its LEADING decimal digits, ignoring any trailing
    // prerelease/build suffix ("15-rc1" -> 15). A plain `p.parse().ok()` drops
    // the whole "15-rc1" component, collapsing "1.0.15-rc1" to [1, 0] and
    // misordering it against "1.0.11" — the advisory would recommend the wrong
    // side. A fully non-numeric component still yields None (dropped), matching
    // the Swift leg's `leadingInt`.
    let parse = |s: &str| -> Vec<u64> {
        s.split('.')
            .filter_map(|p| {
                let digits: String = p.chars().take_while(|c| c.is_ascii_digit()).collect();
                if digits.is_empty() {
                    None
                } else {
                    digits.parse().ok()
                }
            })
            .collect()
    };
    let a_parts = parse(a);
    let b_parts = parse(b);
    if a_parts.is_empty() || b_parts.is_empty() {
        return false;
    }
    compare_version_components(&a_parts, &b_parts) == std::cmp::Ordering::Greater
}

#[cfg(test)]
#[path = "version_skew_advisory_tests.rs"]
mod tests;
