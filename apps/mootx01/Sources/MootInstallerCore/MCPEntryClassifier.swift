// MCPEntryClassifier.swift
//
// MCP connection ownership: classification of an existing direct entry. Overview: MCPEntryOwnership.swift.

import Foundation

/// Classifies a decoded MCP server entry's ownership. Pure — no filesystem
/// access; callers resolve the entry's presence/absence and hand the decoded
/// object (or env map) to `classify`.
public enum MCPEntryClassifier {
    /// Classify a JSON-decoded `mcpServers.<name>` entry (the object value,
    /// e.g. `{"command":...,"args":[...],"env":{...}}` or
    /// `{"type":"http","url":...}`). Callers pass only entries already known
    /// to exist under the server name.
    ///
    /// A positive SHAPE check runs first. Classifying `.oursDefault` from the
    /// mere absence of an env override, without checking that the entry looks
    /// like ours, would make a malformed entry (`{}`) or a user's own unrelated
    /// server under the key `"mootx01"` auto-removable on a routine
    /// `mootx01 install` once a plugin is present. An entry must resolve to the
    /// `mootx01` binary (command basename + `serve`/`proxy` args) OR the
    /// loopback daemon endpoint (`isLoopbackDaemonURL`) before its env is even
    /// considered; anything else is `.foreign` — reported by name, never
    /// removed — regardless of its env block.
    ///
    /// Once the shape check passes, the one way an entry selects a
    /// non-default estate is the `--db` argument: the estate catalog names
    /// every estate, and no environment value selects one, so an entry's
    /// `env` block never bears on which estate it reaches. HTTP entries reach
    /// whatever estate the resident daemon holds. Everything that passes the
    /// shape check without `--db` is `.oursDefault`.
    public static func classify(entry: [String: Any]) -> MCPEntryOwnership {
        guard looksLikeOurs(entry) else {
            return .foreign(reason: "entry shape does not resolve to the mootx01 binary or the loopback daemon endpoint")
        }
        // `serve --db <value>` selects another estate. Removing such an entry
        // would silently collapse the user's estate isolation into the
        // default estate. Both ArgumentParser spellings count: the
        // space-separated `--db <value>` (a standalone "--db" element) and the
        // equals form `--db=<value>` (a single element).
        if let args = entry["args"] as? [String],
           args.contains(where: { $0 == "--db" || $0.hasPrefix("--db=") }) {
            return .foreign(reason: "args override: --db")
        }
        return .oursDefault
    }

    /// Positive shape check: does `entry` actually look like an
    /// entry this installer itself would write?
    ///
    /// - Command/stdio shape: `command`'s last path component is exactly
    ///   `"mootx01"` (matches either the bare binary name or the absolute
    ///   placed-binary path), AND `args` contains `"serve"` or `"proxy"` —
    ///   the only two stdio shapes the installer ever writes.
    /// - HTTP shape: `url` matches the loopback daemon endpoint exactly
    ///   (`isLoopbackDaemonURL`) — the ONLY port this installer's default
    ///   wiring ever writes. A loopback URL on a non-default port does NOT
    ///   match: it may point at a different, deliberately-scoped daemon
    ///   instance (the HTTP analogue of an env override), so it fails the
    ///   shape check and is reported rather than assumed identical.
    ///
    /// A malformed entry (e.g. `{}`), an entry with neither key, or a
    /// foreign command/URL under our key name all fail this check.
    private static func looksLikeOurs(_ entry: [String: Any]) -> Bool {
        if let url = entry["url"] as? String {
            return isLoopbackDaemonURL(url)
        }
        if let command = entry["command"] as? String,
           URL(fileURLWithPath: command).lastPathComponent == "mootx01",
           let args = entry["args"] as? [String],
           args.contains("serve") || args.contains("proxy") {
            return true
        }
        return false
    }

    /// True only for the exact loopback daemon endpoint this installer
    /// writes: `http://127.0.0.1:<defaultResidentPort>` or
    /// `http://localhost:<defaultResidentPort>`, with nothing else in the
    /// string (no path, query, userinfo, or trailing characters after the
    /// port digits).
    private static func isLoopbackDaemonURL(_ url: String) -> Bool {
        for host in ["127.0.0.1", "localhost"] {
            let prefix = "http://\(host):\(MootPaths.defaultResidentPort)"
            if url == prefix { return true }
        }
        return false
    }
}
