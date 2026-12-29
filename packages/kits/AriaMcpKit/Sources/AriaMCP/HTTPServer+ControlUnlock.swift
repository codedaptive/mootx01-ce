// HTTPServer+ControlUnlock.swift

import Foundation
import LoopbackHTTP
import SubstrateTypes

extension HTTPServer {
    /// POST /api/control/unlock
    ///
    /// Grants the requested sensitivity tier. The daemon validates only that the
    /// proof timestamp is fresh (within 10 seconds of its own clock). It verifies
    /// no credential: any loopback process that sends a fresh timestamp is granted
    /// the tier. BUG K-163.
    ///
    /// Request body (application/json):
    /// ```json
    /// {
    ///   "tier": "restricted"|"secret",
    ///   "proof": {"ts": <unix ms integer>}
    /// }
    /// ```
    ///
    /// Response body (application/json):
    /// ```json
    /// {
    ///   "ok": true,
    ///   "tier": "restricted"|"secret",
    ///   "expiresAt": "<ISO8601 UTC string>"
    /// }
    /// ```
    static func controlUnlock(request: HTTPRequest, dispatcher: ARIA_MCPDispatcher) async -> HTTPResponse {
        func badRequest(_ msg: String) -> HTTPResponse {
            let body = Data(("{\"error\":\"\(msg)\"}").utf8)
            return HTTPResponse(status: 400, headers: ["Content-Type": "application/json"], body: body)
        }

        // Parse request body as JSON.
        guard let root = drainingAutoreleasePool({
            try? JSONSerialization.jsonObject(with: request.body) as? [String: Any]
        }) else {
            return badRequest("invalid_json")
        }

        // Validate tier field.
        guard let tierRaw = root["tier"] as? String,
              let tier = SensitivityTier(rawValue: tierRaw) else {
            return badRequest("invalid_tier — must be 'restricted' or 'secret'")
        }

        // Validate proof: must be a dict with a "ts" unix-millisecond timestamp.
        guard let proof = root["proof"] as? [String: Any],
              let proofTsMs = proof["ts"] as? Int else {
            return badRequest("missing_proof — proof.ts (unix ms) required")
        }

        // Freshness check: reject if proof timestamp is more than 10 seconds old
        // or more than 5 seconds in the future (clock skew allowance).
        // This is the endpoint's only check, and it verifies no credential
        // (BUG K-163): any loopback process that sends a fresh timestamp is granted
        // the tier.
        let now = Date()
        let nowMs = Int(EpochMillis.from(now))
        // `proofTsMs` comes from the request body and may be any `Int`;
        // a plain subtraction traps on overflow (`Int.min - now`), which
        // would let any loopback process crash the daemon. An overflowing
        // difference is outside the window by definition, so it is refused.
        let (skewMs, overflowed) = proofTsMs.subtractingReportingOverflow(nowMs)
        guard !overflowed, skewMs > -10_000 && skewMs < 5_000 else {
            return HTTPResponse(
                status: 403,
                headers: ["Content-Type": "application/json"],
                body: Data(#"{"error":"proof_stale — timestamp outside ±10s window"}"#.utf8)
            )
        }

        // Grant the tier on the dispatcher's ledger. In full mode recall reads
        // it; in community mode the dispatcher's default Community recall
        // authority reads it, so the owner's verified session reviews up to
        // the grant (a restricted LAN session stays capped at .elevated;
        // stable provider calls are not lifted). Actor isolation requires
        // await.
        let ledger = dispatcher.sensitivityUnlockLedger
        switch tier {
        case .restricted:
            await ledger.grantRestricted(now: now)
        case .secret:
            await ledger.grantSecret(now: now)
        }

        // Read back the resulting expiry for the response.
        let iso = iso8601Formatter()
        if let (_, expiresAt) = await ledger.grantStateSnapshot(now: now) {
            let expiresStr = iso.string(from: expiresAt)
            let body = Data(
                #"{"ok":true,"tier":"\#(tier.rawValue)","expiresAt":"\#(expiresStr)"}"#.utf8
            )
            Logging.stderr.log("\(tier.rawValue) grant issued, expires \(expiresStr)")
            return HTTPResponse(status: 200, headers: ["Content-Type": "application/json"], body: body)
        } else {
            // Should not happen — we just granted. Return ok without expiry.
            Logging.stderr.log("grant issued but ledger returned nil snapshot immediately after")
            return HTTPResponse(
                status: 200,
                headers: ["Content-Type": "application/json"],
                body: Data(#"{"ok":true,"tier":"\#(tier.rawValue)","expiresAt":null}"#.utf8)
            )
        }
    }
}
