//! `classify`: whether an existing direct MCP entry is ours on the default estate.

use serde_json::Value;

use super::McpEntryOwnership;

/// The exact loopback daemon port this installer's default wiring ever
/// writes. Mirrors Swift's `MootPaths.defaultResidentPort`. A loopback URL
/// on any OTHER port fails the shape check in `classify` (see its doc
/// comment) — a known Swift/Rust asymmetry (the plugin-ownership rule's recorded static-port
/// limitation, #3) does not change this: the classifier is intentionally
/// conservative rather than permissive.
const DEFAULT_RESIDENT_PORT: u16 = 4242;

/// Classify a JSON-decoded `mcpServers.<name>` entry value (e.g.
/// `{"command":...,"args":[...],"env":{...}}` or `{"type":"http","url":...}`).
///
/// A positive SHAPE check runs first (`looks_like_ours`). Without it an
/// entry with no env override, such as a malformed `{}` or a user's own server
/// under the key `"mootx01"`, would classify `OursDefault` and be auto-removable
/// on a routine install once a plugin is present. An entry must resolve to the
/// `mootx01` binary (command basename + `serve`/`proxy` args) OR the exact
/// loopback daemon endpoint before its arguments are considered; anything else
/// is `Foreign`, reported by name and never removed.
///
/// Once the shape check passes, the one way an entry selects a non-default
/// estate is the `--db` argument: the estate catalog names every estate, and
/// no environment value selects one, so an entry's `env` block never bears
/// on which estate it reaches. HTTP entries reach whatever estate the
/// resident daemon holds. Everything that passes the shape check without
/// `--db` is `OursDefault`.
pub fn classify(entry: &Value) -> McpEntryOwnership {
    if !looks_like_ours(entry) {
        return McpEntryOwnership::Foreign(
            "entry shape does not resolve to the mootx01 binary or the loopback daemon endpoint"
                .to_string(),
        );
    }
    // `serve --db <value>` selects another estate. Removing such an entry
    // would silently collapse the user's estate isolation into the default
    // estate. Both spellings count: the space-separated `--db <value>` (a
    // standalone "--db" element) and the equals form `--db=<value>`.
    let selects_estate = entry
        .get("args")
        .and_then(|v| v.as_array())
        .map(|args| {
            args.iter()
                .filter_map(|a| a.as_str())
                .any(|a| a == "--db" || a.starts_with("--db="))
        })
        .unwrap_or(false);
    if selects_estate {
        McpEntryOwnership::Foreign("args override: --db".to_string())
    } else {
        McpEntryOwnership::OursDefault
    }
}

/// Positive shape check: does `entry` actually look like an
/// entry this installer itself would write?
///
/// - Command/stdio shape: `command`'s last path component (basename) is
///   exactly `"mootx01"` (matches either the bare binary name or the
///   absolute placed-binary path), AND `args` contains `"serve"` or
///   `"proxy"` — the only two stdio shapes the installer ever writes.
/// - HTTP shape: `url` matches the loopback daemon endpoint exactly
///   (`is_loopback_daemon_url`) — the ONLY port this installer's default
///   wiring ever writes. A loopback URL on a non-default port does NOT
///   match: it may point at a different, deliberately-scoped daemon
///   instance (the HTTP analogue of an env override), so it fails the
///   shape check and is reported rather than assumed identical.
///
/// A malformed entry (e.g. `{}`), an entry with neither key, or a foreign
/// command/URL under our key name all fail this check.
fn looks_like_ours(entry: &Value) -> bool {
    if let Some(url) = entry.get("url").and_then(|v| v.as_str()) {
        return is_loopback_daemon_url(url);
    }
    if let Some(command) = entry.get("command").and_then(|v| v.as_str()) {
        let basename = std::path::Path::new(command)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        let recognized_args = entry
            .get("args")
            .and_then(|v| v.as_array())
            .map(|args| {
                args.iter().any(|a| {
                    matches!(a.as_str(), Some("serve") | Some("proxy"))
                })
            })
            .unwrap_or(false);
        return basename == "mootx01" && recognized_args;
    }
    false
}

/// True only for the exact loopback daemon endpoint this installer writes:
/// `http://127.0.0.1:<DEFAULT_RESIDENT_PORT>` or
/// `http://localhost:<DEFAULT_RESIDENT_PORT>`, with nothing else in the
/// string (no path, query, userinfo, or trailing characters after the port
/// digits).
fn is_loopback_daemon_url(url: &str) -> bool {
    for host in ["127.0.0.1", "localhost"] {
        let expected = format!("http://{host}:{DEFAULT_RESIDENT_PORT}");
        if url == expected {
            return true;
        }
    }
    false
}

#[cfg(test)]
#[path = "classify_tests.rs"]
mod tests;
