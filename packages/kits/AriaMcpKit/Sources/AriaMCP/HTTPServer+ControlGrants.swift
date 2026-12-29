// HTTPServer+ControlGrants.swift

import Foundation
import LoopbackHTTP

extension HTTPServer {
    // MARK: - out-of-band sensitivity grants sensitivity-grant control endpoints

    /// GET /api/control/grants
    ///
    /// Returns the current sensitivity grant state. Loopback-only (enforced by
    /// the caller's CORS/origin gate). Never surfaced on the JSON-RPC/MCP layer.
    ///
    /// Response body (application/json):
    /// ```json
    /// {
    ///   "tier": "restricted"|"secret"|null,
    ///   "expiresAt": "<ISO8601 UTC string>"|null
    /// }
    /// ```
    /// `tier` and `expiresAt` are both null when neither tier is currently granted.
    static func controlGrants(dispatcher: ARIA_MCPDispatcher) async -> HTTPResponse {
        // Both modes hold a ledger: full mode the ToolDispatcher's, community
        // mode the dispatcher's own (the one its recall authority reads).
        let now = Date()
        let iso = iso8601Formatter()
        if let (tier, expiresAt) = await dispatcher.sensitivityUnlockLedger.grantStateSnapshot(now: now) {
            let expiresStr = iso.string(from: expiresAt)
            // Hand-construct JSON — struct encoding would be fine too, but the
            // shape is simple enough that raw concatenation avoids an import.
            let body = Data(
                #"{"tier":"\#(tier.rawValue)","expiresAt":"\#(expiresStr)"}"#.utf8
            )
            return HTTPResponse(status: 200, headers: ["Content-Type": "application/json"], body: body)
        } else {
            return HTTPResponse(
                status: 200,
                headers: ["Content-Type": "application/json"],
                body: Data(#"{"tier":null,"expiresAt":null}"#.utf8)
            )
        }
    }

    /// POST /api/control/lock
    ///
    /// Drops all active sensitivity grants immediately. Idempotent — safe to
    /// call when no grants are active. Does not require a proof: the local user
    /// can always lock (dropping grants is never a privilege escalation).
    ///
    /// Response body (application/json): `{"ok":true}`
    static func controlLock(dispatcher: ARIA_MCPDispatcher) async -> HTTPResponse {
        // Drops the grant on the dispatcher's ledger in either mode.
        await dispatcher.sensitivityUnlockLedger.lock()
        Logging.stderr.log("all sensitivity grants locked")
        return HTTPResponse(
            status: 200,
            headers: ["Content-Type": "application/json"],
            body: Data(#"{"ok":true}"#.utf8)
        )
    }

    /// ISO8601 formatter for UTC timestamps in control endpoint responses.
    ///
    /// Returns a UTC `YYYY-MM-DDTHH:MM:SSZ` string — no fractional seconds,
    /// for compactness. Recipients can compare against `Date.now` to compute
    /// the remaining grant window.
    static func iso8601Formatter() -> ISO8601DateFormatter {
        let fmt = ISO8601DateFormatter()
        fmt.formatOptions = [.withInternetDateTime]
        fmt.timeZone = TimeZone(identifier: "UTC")!
        return fmt
    }
}
