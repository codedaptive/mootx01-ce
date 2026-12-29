// TunnelReviewLedger+Serialize.swift
//
// Canonical serialization of a TunnelReviewLedger (determinism contract in
// the TunnelReviewLedger.swift header).

import Foundation

extension TunnelReviewLedger {

    // MARK: Serialize (canonical)

    /// Canonical serialization per the determinism contract. Returns nil
    /// when the ledger holds nothing at all (no owned content AND no
    /// unknown tenant keys) so an untouched tunnel keeps `ext` NULL.
    public func serialized() -> String? {
        var pairs: [(String, JSONCanonicalValue)] = unknown
        if let reviewedBy {
            pairs.append(("reviewedBy", .string(reviewedBy)))
        }
        if !endorsements.isEmpty {
            pairs.append(("endorsements", Self.entriesValue(endorsements)))
        }
        if !objections.isEmpty {
            pairs.append(("objections", Self.entriesValue(objections)))
        }
        guard !pairs.isEmpty else { return nil }
        return JSONCanonicalValue.object(pairs).canonicalSerialized()
    }

    private static func entriesValue(_ entries: [TunnelReviewEntry]) -> JSONCanonicalValue {
        .array(entries.map { e in
            // Entry keys in byte order: at < by < tier. The canonical
            // serializer re-sorts anyway; listing them sorted keeps the
            // in-memory form and the wire form visibly identical.
            .object([
                ("at", .string(e.atISO)),
                ("by", .string(e.by)),
                ("tier", .int(Int64(e.tier)))
            ])
        })
    }
}
