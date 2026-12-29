// BotLink.swift
//
// The botLink one-shot MCP transport engine — the explicit AI data
// path for cloud agents whose only channel to this Mac is a permissioned
// one-shot shell (command string in, stdout back on exit).
//
// SECURITY BOUNDARY: the estate never leaves the Mac. botLink is a local
// hop, not a server — it POSTs to the loopback daemon or spawns a local
// serve subprocess, and nothing else. `validateLoopbackHTTP` is the gate:
// any `--http` value that is not 127.0.0.1 / localhost / [::1] over plain
// http, or that addresses anything below the root path, is rejected
// BEFORE any request is constructed (fails CLOSED, exit 64, zero requests
// sent). The host guard mirrors ProxyCommand's inline guard; it is not
// factored out of ProxyCommand, so the two stay independent. The root-path
// restriction exists because the daemon's control plane shares this
// listener: an unrestricted path would let this transport reach
// `POST /api/control/unlock` and grant a sensitivity tier without meeting
// the unlock authority.
//
// Engine/wrapper split: BotLink.swift and its BotLink+*.swift extensions are
// the testable engine (MootInstallerCore,
// exercised by BotLinkCommandTests via closure-injected transports). The
// `mootx01` executable target's BotLinkWiring.swift wires real transports
// (URLSession POST / McpOneShot serve subprocess) around it.
//
// stdout contract: exactly ONE JSON value per invocation, no banners, no
// log lines. All diagnostics belong on stderr. Exit codes are normative:
//   0  — MCP result with isError false/absent (stdout: the result JSON)
//   2  — tool ran, isError true            (stdout: the result JSON)
//   1  — transport/daemon/parse failure    (stdout: {"ok":false,"error":…})
//   64 — usage / bad argv / non-loopback --http ({"ok":false,"error":…})
// Exit 2 vs 0 is load-bearing: a failed recall must be distinguishable
// from a dead hop without parsing prose.

import Foundation

/// The botLink engine: pure helpers + the four subcommand operations.
public enum BotLink {

    // MARK: - Loopback guard (security boundary)

    /// Validate a `--http` override as a loopback-only HTTP URL addressing
    /// the MCP JSON-RPC endpoint at the server root.
    ///
    /// Accepts exactly `http://127.0.0.1`, `http://localhost`, and
    /// `http://[::1]` (any port) with no path beyond the root. Everything
    /// else — other hosts, https, non-http schemes, unparseable strings —
    /// returns `nil` and the command layer exits 64 WITHOUT constructing
    /// any request (fails CLOSED).
    ///
    /// ROOT-PATH ONLY. botLink is an MCP JSON-RPC
    /// transport and speaks to the dispatcher at `/` — nothing else. The
    /// daemon also serves control-plane routes on the same loopback
    /// listener (`POST /api/control/unlock` grants a sensitivity tier on a
    /// fresh timestamp alone, because authentication is the CLI's job —
    /// see HTTPServer.route). A guard that validated only scheme and host
    /// would let `botlink rpc --http http://127.0.0.1:4242/api/control/unlock`
    /// POST a caller-authored body straight to that route, silently
    /// granting the secret tier and bypassing `mootx01 unlock`'s
    /// LocalAuthentication gate. Restricting the path here closes that by
    /// construction and keeps future `/api/control/*` routes unreachable
    /// from this transport without further work.
    ///
    /// A query or fragment is rejected for the same reason: neither has a
    /// legitimate use on the JSON-RPC endpoint, and `url.path` alone does
    /// not capture them.
    ///
    /// PORT RANGE. `URL(string:)` does not range-check
    /// the port — it parses `:99999` happily and reports `port == 99999`.
    /// That value flows to `McpLoopback.daemonAlive`, whose `UInt16(port)`
    /// narrowing TRAPS ("Not enough bits to represent the passed value")
    /// and kills the process. Bounding the port here turns a crash into a
    /// clean exit 64. A negative port needs no check: `URL(string:)`
    /// already returns nil for `http://127.0.0.1:-1`.
    ///
    /// - Parameter urlString: the raw `--http` argument.
    /// - Returns: the parsed URL when loopback-valid, else `nil`.
    public static func validateLoopbackHTTP(_ urlString: String) -> URL? {
        guard let url = URL(string: urlString),
              url.scheme == "http",
              let host = url.host,
              host == "127.0.0.1" || host == "localhost" || host == "::1" else {
            return nil
        }
        // Root path only: "" (no trailing slash) and "/" are the two
        // spellings of the JSON-RPC endpoint; anything deeper is a
        // different route and is refused.
        guard url.path.isEmpty || url.path == "/",
              url.query == nil,
              url.fragment == nil else {
            return nil
        }
        // An explicit port must be a real TCP port. Absent is fine — the
        // caller resolves the daemon port downstream.
        if let port = url.port, port < 1 || port > 65535 {
            return nil
        }
        return url
    }
}
