// CommunityLANCoordinator+Route.swift
//
// The LAN lane's authentication and routing: the response to one parsed
// request, with the constant-time token compare and the ledger reads it uses.
//
// TOKEN COMPARISON
// ────────────────────────────────────────────────────────────────────────────
// Bearer tokens are compared using constant-time SHA-256 digest equality:
// SHA-256(presented) vs SHA-256(stored), compared byte-by-byte without early
// exit. This prevents timing side-channels on the surface, which is LAN-bindable when configured.
// Ordinary String == is a variable-time comparison and must NOT be used.

import CryptoKit
import Foundation
import LoopbackHTTP

extension CommunityLANCoordinator {

    /// The response the connection's thread sends for one request.
    ///
    /// AUTHENTICATION: every request must carry the correct Bearer token.
    ///   - Missing or wrong token → HTTP 401, body {"error":"unauthorized"}
    ///   - Expired token          → HTTP 401, body {"error":"lan-credential-expired"}
    ///   - Valid token            → request is handled
    ///
    /// ENCODING: a record or record-list reply that fails to encode answers HTTP 500, body
    /// {"error":"unexpected-failure"}.
    ///
    /// INELIGIBLE RECORDS: a record that does not meet all three eligibility
    /// criteria returns HTTP 404 — identical to an unknown record. This is
    /// intentional: the LAN surface must not leak whether an ineligible record
    /// exists.
    static func lanResponse(
        to request: HTTPRequest,
        credential: LANCredential,
        ledgerURL: URL,
        now: Date
    ) -> HTTPResponse {
        guard let token = request.bearerToken else {
            // No token at all → 401 unauthorized.
            return HTTPResponse(
                status: 401,
                headers: ["Content-Type": "application/json"],
                body: Data(#"{"error":"unauthorized"}"#.utf8)
            )
        }

        // Token present but expired? Each compare is constant-time (over SHA-256 digests).
        // A wrong token, or a right and valid one, is compared twice, here and in the guard
        // below; a right, expired token once, here.
        if constantTimeTokenEqual(token, credential.token) && !credential.isValid(at: now) {
            // Matched credential but expired → distinguishable 401 with the contract error code.
            return HTTPResponse(
                status: 401,
                headers: ["Content-Type": "application/json"],
                body: Data(#"{"error":"lan-credential-expired"}"#.utf8)
            )
        }

        // Wrong token (could be expired AND wrong — treat as unauthorized).
        guard constantTimeTokenEqual(token, credential.token) else {
            return HTTPResponse(
                status: 401,
                headers: ["Content-Type": "application/json"],
                body: Data(#"{"error":"unauthorized"}"#.utf8)
            )
        }

        // Authenticated. Route the request.
        let path = request.path
        if path == "/records" {
            // List all eligible record IDs.
            let ledger = readLedger(from: ledgerURL)
            let eligibleIDs = ledger.values
                .filter { isLANEligibleStatic($0) }
                .map { $0.recordID }
                .sorted()
            if let body = try? JSONSerialization.data(withJSONObject: eligibleIDs) {
                return HTTPResponse.json(status: 200, body: body)
            }
            // No input reaches this today (a [String] always encodes); it stays as the try? failure arm.
            return HTTPResponse.json(status: 500, body: Data(#"{"error":"unexpected-failure"}"#.utf8))
        } else if path.hasPrefix("/records/") {
            // Fetch one record by ID.
            let recordID = String(path.dropFirst("/records/".count))
            guard !recordID.isEmpty else { return HTTPResponse.notFound }
            let ledger = readLedger(from: ledgerURL)
            // Find the entry — check eligibility BEFORE returning any content.
            // An ineligible record returns 404 (same as unknown record — no leakage).
            guard let entry = ledger.values.first(where: { $0.recordID == recordID }),
                  isLANEligibleStatic(entry) else {
                // Unknown or ineligible — both return 404 (no information leakage).
                return HTTPResponse.notFound
            }
            // Return a minimal JSON representation of the record.
            let payload: [String: Any] = [
                "recordID":      entry.recordID,
                "destinationID": entry.destinationID,
                "sensitivity":   entry.sensitivity,
                "exportEligible": entry.exportEligible,
                "lanEligible":   entry.lanEligible,
            ]
            if let body = try? JSONSerialization.data(withJSONObject: payload) {
                return HTTPResponse.json(status: 200, body: body)
            }
            // No input reaches this today (String and Bool values always encode); it stays as the try? failure arm.
            return HTTPResponse.json(status: 500, body: Data(#"{"error":"unexpected-failure"}"#.utf8))
        }
        return HTTPResponse.notFound
    }

    /// Compare two strings for equality in constant time.
    ///
    /// Uses SHA-256 digests of both values and compares all 32 bytes with bitwise-OR
    /// accumulation — no early exit on mismatch. This eliminates timing side-channels
    /// that could allow an attacker to brute-force the bearer token by measuring
    /// response latency.
    ///
    /// Rationale: when configured to bind 0.0.0.0 the LAN surface is reachable by
    /// all hosts on the local network. An attacker with local network access could mount a timing
    /// attack against a naive String == comparison. SHA-256 digest comparison is the
    /// standard mitigation: hash both sides, compare 32 bytes, accumulate with XOR|OR
    /// so every byte is always read regardless of mismatch position.
    private static func constantTimeTokenEqual(_ presented: String, _ stored: String) -> Bool {
        let presentedDigest = Data(SHA256.hash(data: Data(presented.utf8)))
        let storedDigest = Data(SHA256.hash(data: Data(stored.utf8)))
        // Both digests are always 32 bytes. Compare all 32 regardless of first mismatch.
        var result: UInt8 = 0
        for (a, b) in zip(presentedDigest, storedDigest) {
            result |= a ^ b
        }
        return result == 0
    }

    /// Read the capture ledger. Returns empty dict on error.
    private static func readLedger(from url: URL) -> [String: LANLedgerEntry] {
        guard let data = try? Data(contentsOf: url),
              let ledger = try? JSONDecoder().decode([String: LANLedgerEntry].self, from: data) else {
            return [:]
        }
        return ledger
    }

    /// Eligibility check reusable without actor isolation (static version).
    private static func isLANEligibleStatic(_ entry: LANLedgerEntry) -> Bool {
        let sensitivityOK = entry.sensitivity == "normal" || entry.sensitivity == "elevated"
        return sensitivityOK && entry.exportEligible && entry.lanEligible
    }
}
