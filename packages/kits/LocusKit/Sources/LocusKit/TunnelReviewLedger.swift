// TunnelReviewLedger.swift
//
// The review-ladder endorsement ledger carried in the tunnels table's
// nullable JSON `ext` column.
//
// Ladder: Rejected / Proposed / Endorsed / Accepted. A model (AI)
// reviewer may reject and endorse; ONLY the user accepts — edge
// activation stays human-authoritative. "Endorsed" is NOT a lifecycle
// case: it is bit 14 of `operationalBitmap` on a still-`.proposed`
// tunnel, and this ledger is the record behind that bit.
//
// ## Wire shape (identical in both ports, canonical serialization)
//
// ```json
// {
//   "endorsements": [{"at": "2026-08-07T12:00:00Z", "by": "claude", "tier": 2}],
//   "objections":   [{"at": "2026-08-07T12:05:00Z", "by": "apple-onboard", "tier": 2}],
//   "reviewedBy":   "owner"
// }
// ```
//
// - `endorsements` — one entry per DISTINCT endorser id ("one vote per
//   endorser"): re-endorsement by the same id updates `at`/`tier` only.
// - `objections` — model objections, same one-per-reviewer rule.
// - `reviewedBy` — identity of the most recent lifecycle reviewer
//   (user accept/reject via `respondToTunnel`, or the model reviewer
//   that withdrew the proposal). Recorded on every transition.
// - `tier` — the contradiction-tier lens the reviewer judged under
//   (1 typed / 2 lexical-structural / 3 lexical-value).
//
// ## Determinism contract
//
// Serialization is CANONICAL and must be byte-identical across the
// Swift and Rust ports for identical inputs:
// - object keys sorted byte-lexicographically at EVERY level,
// - entry arrays sorted by `by` ascending (byte order),
// - compact output (no whitespace),
// - string escaping mirrors serde_json exactly: `\"`, `\\`, `\b`,
//   `\f`, `\n`, `\r`, `\t`, and `\u00xx` (lowercase hex) for all
//   other control characters; everything else is raw UTF-8,
// - empty arrays and nil `reviewedBy` are OMITTED,
// - timestamps are whole-second UTC ISO-8601 (`yyyy-MM-ddTHH:mm:ssZ`)
//   formatted by the shared civil-calendar algorithm in
//   TunnelReviewLedger+ISOTimestamp.swift — never a
//   platform formatter, so both ports emit identical bytes.
//
// Cross-port caveat (documented, not load-bearing): non-integer
// numbers inside UNKNOWN keys round-trip via each port's
// shortest-representation float formatter; the ledger's own fields are
// strings and integers only, so ledger-managed content is always
// byte-identical.
//
// ## Tolerance contract
//
// - nil / empty `ext` parses to the empty ledger.
// - Unknown top-level keys are preserved verbatim on rewrite (the
//   `ext` column is the one forward-compat slot per entity — this
//   ledger must coexist with future tenants).
// - Malformed JSON, or a KNOWN key with the wrong shape, is
//   corruption: parsing throws `LocusKitError.invalidContent`
//   (fail-loud per house discipline — never silently overwritten).

import Foundation

// MARK: - Ledger

/// Parsed form of the tunnel `ext` review ledger. See the file header
/// for the wire shape, determinism, and tolerance contracts.
public struct TunnelReviewLedger: Sendable, Equatable {

    /// Identity of the most recent lifecycle reviewer (accept/reject).
    public internal(set) var reviewedBy: String?
    /// One entry per distinct endorser, kept sorted by `by` (byte order).
    public internal(set) var endorsements: [TunnelReviewEntry]
    /// One entry per distinct model objector, kept sorted by `by`.
    public internal(set) var objections: [TunnelReviewEntry]
    /// Unknown top-level `ext` keys, preserved verbatim on rewrite.
    /// Internal: shape is an implementation detail of the codec.
    var unknown: [(key: String, value: JSONCanonicalValue)]

    /// The three keys this ledger owns inside `ext`. Everything else is
    /// another tenant's and passes through untouched.
    static let ownedKeys: Set<String> = ["reviewedBy", "endorsements", "objections"]

    /// Empty ledger (fresh tunnel, no review activity).
    public init() {
        self.reviewedBy = nil
        self.endorsements = []
        self.objections = []
        self.unknown = []
    }

    // MARK: Derived facts

    /// Distinct endorser count — the base of the review-queue weight.
    public var distinctEndorserCount: Int { endorsements.count }

    /// True when the ledger holds BOTH a model endorsement and a model
    /// objection — the contested condition (bit 15).
    public var isContestedEvidence: Bool {
        !endorsements.isEmpty && !objections.isEmpty
    }

    /// Latest review activity (endorsement or objection) as canonical
    /// ISO — lexicographic max IS chronological max for this format.
    /// Nil when no model review has happened.
    public var latestActivityISO: String? {
        (endorsements + objections).map(\.atISO).max()
    }
}
