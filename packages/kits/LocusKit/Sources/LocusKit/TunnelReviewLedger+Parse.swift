// TunnelReviewLedger+Parse.swift
//
// Parsing a tunnel's `ext` JSON into a TunnelReviewLedger: tolerant of
// unknown keys, fail-loud on corruption (tolerance contract in the
// TunnelReviewLedger.swift header).

import Foundation

extension TunnelReviewLedger {

    // MARK: Parse (tolerant of unknown keys, fail-loud on corruption)

    /// Parse a tunnel's `ext` JSON into a ledger.
    ///
    /// nil / empty / whitespace-only `ext` yields the empty ledger.
    /// Malformed JSON, a non-object top level, or a KNOWN key with the
    /// wrong shape throws `LocusKitError.invalidContent` — corruption is
    /// surfaced, never silently overwritten. Unknown keys are captured
    /// for verbatim re-emission.
    public static func parse(_ ext: String?) throws -> TunnelReviewLedger {
        guard let ext, !ext.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            return TunnelReviewLedger()
        }
        let root: JSONCanonicalValue
        do {
            root = try JSONCanonicalValue.parse(ext)
        } catch {
            throw LocusKitError.invalidContent(
                "tunnel ext is not valid JSON (fail-loud, not overwritten): \(error)")
        }
        guard case .object(let pairs) = root else {
            throw LocusKitError.invalidContent(
                "tunnel ext must be a JSON object, got: \(ext.prefix(80))")
        }
        var ledger = TunnelReviewLedger()
        for (key, value) in pairs {
            switch key {
            case "reviewedBy":
                guard case .string(let s) = value else {
                    throw LocusKitError.invalidContent(
                        "tunnel ext reviewedBy must be a string")
                }
                ledger.reviewedBy = s
            case "endorsements":
                ledger.endorsements = try Self.entries(from: value, key: "endorsements")
            case "objections":
                ledger.objections = try Self.entries(from: value, key: "objections")
            default:
                ledger.unknown.append((key, value))
            }
        }
        // Canonical in-memory order matches the wire order.
        ledger.endorsements.sort { $0.by.utf8Lexicographic($1.by) }
        ledger.objections.sort { $0.by.utf8Lexicographic($1.by) }
        return ledger
    }

    private static func entries(
        from value: JSONCanonicalValue, key: String
    ) throws -> [TunnelReviewEntry] {
        guard case .array(let items) = value else {
            throw LocusKitError.invalidContent("tunnel ext \(key) must be an array")
        }
        return try items.map { item in
            guard case .object(let fields) = item else {
                throw LocusKitError.invalidContent(
                    "tunnel ext \(key) entries must be objects")
            }
            var by: String?
            var at: String?
            var tier: Int?
            for (k, v) in fields {
                switch (k, v) {
                case ("by", .string(let s)): by = s
                case ("at", .string(let s)): at = s
                case ("tier", .int(let n)): tier = Int(n)
                default:
                    // A known-key entry with an unexpected field is
                    // corruption of ledger-owned data — fail loud.
                    throw LocusKitError.invalidContent(
                        "tunnel ext \(key) entry has unexpected field \(k)")
                }
            }
            guard let by, let at, let tier else {
                throw LocusKitError.invalidContent(
                    "tunnel ext \(key) entry missing by/at/tier")
            }
            return TunnelReviewEntry(by: by, atISO: at, tier: tier)
        }
    }
}
