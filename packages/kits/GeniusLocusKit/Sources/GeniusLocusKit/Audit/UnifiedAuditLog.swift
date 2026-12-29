// Over 150 lines: the Codable extension sets the private(set) `entries` and calls the private compareBytes, so it stays in this file with the struct and its add/merge ingress.
// UnifiedAuditLog.swift
//
// Per-estate unified audit log for GeniusLocusKit.
//
// The substrate composes two storage tiers under one estate —
// LocusKit (drawers, knowledge graph) and CorpusKit (RAG bundles).
// Each tier records its own append-only audit events. The unified log
// merges those two streams into one G-Set CRDT per estate so projection,
// asOf reconstruction, and recovery span both tiers.
//
// Conceptual model (cookbook §5.1):
//
//   UnifiedAuditEntry  — immutable, content-addressed by SHA-256 over
//                        its wire encoding. Two replicas producing the
//                        same logical mutation produce identical IDs;
//                        the G-Set deduplicates them.
//   UnifiedAuditLog    — G-Set (grow-only set) keyed by entry ID.
//                        `add` is idempotent; `merge` is set union and
//                        therefore commutative, associative, and
//                        idempotent.
//   HLC         — `SubstrateTypes.HLC`. Its `wireBytes` feed each
//                        entry's content id.
//
// Cross-tier ordering:
//
//   HLC supplies a total order across both tiers per cookbook §5.2.
//   The fold sorts the union of entries lexicographically by
//   (physicalTime, logicalCount, nodeID) and applies them in that
//   order; the projection is therefore order-independent given HLC.
//
// Storage:
//
//   The composed kits keep their own per-tier audit storage. This
//   log is an in-memory CRDT structure inside GeniusLocusKit. Callers
//   feed it events; the projection and recovery paths consume the
//   log to produce per-estate state and to rebuild from the audit
//   history.

import Foundation
import SubstrateKernel
import SubstrateTypes

// MARK: - Local HLC

// MARK: - G-Set log

/// Grow-only set of `UnifiedAuditEntry` per cookbook §5.1.
///
/// CRDT properties:
///   - idempotent: re-adding an entry with the same `id` is a no-op.
///   - commutative + associative: `merge` is set union over entry IDs.
///   - convergent: two replicas that exchange entries until quiescent
///     hold identical entry sets and therefore project to identical
///     state (cookbook §5.4).
///
/// The log is a value type (struct) so callers may store it inside an
/// actor or hand snapshots across actor boundaries cheaply. Mutation
/// goes through `add` / `merge` only; reads are pure projections.
public struct UnifiedAuditLog: Sendable {

    /// Backing store keyed by entry content hash for O(1) dedupe.
    /// Keys are `UnifiedAuditEntryKey` wrappers around the 32-byte id;
    /// the dictionary is the canonical G-Set.
    public private(set) var entries: [UnifiedAuditEntryKey: UnifiedAuditEntry]

    /// Count of entries rejected on THIS log's ingress (`add` calls that
    /// failed the content-id check) since the log was constructed.
    ///
    /// Provides observability at the ingress boundary: every `add` call
    /// that rejects an entry increments it, regardless of which caller
    /// invoked `add` (directly, via `add(contentsOf:)`, via `merge`, or
    /// via `Codable` decode). `MaintenanceDaemon.runCycle` reads this
    /// count off the log snapshot `currentAuditLog(in:)` returns and
    /// emits an integrity proposal when it is greater than zero — see
    /// `MaintenanceDecision.decide` step 0.
    ///
    /// Monotonic for the lifetime of this value: it only increases, is
    /// NOT part of the CRDT state (see the custom `==` in UnifiedAuditLog+Equatable.swift, which
    /// compares `entries` only), and is not carried across `merge` —
    /// merging only re-adds entries that already survived the SOURCE
    /// log's own ingress, so a source log's rejections are not
    /// double-counted into the destination log.
    public private(set) var rejectedEntryCount: Int = 0

    /// Initialise from an array of entries. Each entry is validated via
    /// `add`; forged entries (id does not match SHA-256 of wire encoding)
    /// are silently dropped. Honest locally-constructed entries always
    /// pass because `UnifiedAuditEntry.init` computes the id itself.
    public init(entries: [UnifiedAuditEntry] = []) {
        self.entries = [:]
        for e in entries { add(e) }
    }

    public var count: Int { entries.count }
    public var isEmpty: Bool { entries.isEmpty }

    /// Add a single entry. Idempotent for honest entries.
    ///
    /// Security (codex a477800): the entry's content id is recomputed
    /// from its wire encoding on every call. If the recomputed id does
    /// not match `entry.id`, the entry is rejected with an error-level
    /// log, `rejectedEntryCount` is incremented, and the entry is not
    /// inserted. This prevents a peer supplying a forged
    /// (same-id, different-content) entry from overwriting an honest
    /// one in the G-Set, which would break CRDT convergence and
    /// constitute audit forgery. Federation peer-log merge relies on
    /// this defence; any future non-local audit ingress must route
    /// through `add` or `merge` to obtain it.
    public mutating func add(_ entry: UnifiedAuditEntry) {
        guard entry.contentIDMatches() else {
            GLKLog.unifiedAuditLog.error(
                "audit entry rejected on add: id does not match SHA-256 of wire encoding (codex a477800)"
            )
            rejectedEntryCount += 1
            return
        }
        entries[UnifiedAuditEntryKey(id: entry.id)] = entry
    }

    /// Add many entries. Equivalent to repeated `add`; each entry is
    /// individually validated.
    public mutating func add<S: Sequence>(contentsOf seq: S) where S.Element == UnifiedAuditEntry {
        for e in seq { add(e) }
    }

    /// CRDT join. Merging two G-Sets is set union over entry IDs.
    ///
    /// FEDERATION BOUNDARY NOTE: This method is the structural gate
    /// that future federation peer-log merge relies on. Every entry
    /// from a peer-supplied log must route through `merge` (or `add`)
    /// to obtain the content-id verification below. Do not add
    /// alternative ingress paths that bypass this check.
    ///
    /// Each entry's SHA-256 content id is recomputed before insertion.
    /// Forged or corrupted entries are rejected, preserving CRDT
    /// convergence and audit integrity (codex a477800).
    public mutating func merge(_ other: UnifiedAuditLog) {
        for (_, v) in other.entries {
            add(v)  // validated ingress — forged entries dropped
        }
    }

    /// Total ordering across tiers. Primary: HLC. Tie-breakers exist so
    /// two entries with identical HLC and different content still order
    /// deterministically — a corner case but the projection requires it.
    static func compareOrdering(_ a: UnifiedAuditEntry, _ b: UnifiedAuditEntry) -> Bool {
        if a.hlc != b.hlc { return a.hlc < b.hlc }
        if a.tier != b.tier { return a.tier.rawValue < b.tier.rawValue }
        return Self.compareBytes(a.id, b.id)
    }

    private static func compareBytes(_ lhs: [UInt8], _ rhs: [UInt8]) -> Bool {
        let count = min(lhs.count, rhs.count)
        for i in 0..<count {
            if lhs[i] != rhs[i] { return lhs[i] < rhs[i] }
        }
        return lhs.count < rhs.count
    }
}

// MARK: - Codable (custom — validates entry content IDs on every path)
//
// The synthesised `Codable` for `[UnifiedAuditEntryKey: UnifiedAuditEntry]`
// (a non-String-keyed dictionary) encodes as alternating-key-value pairs and
// decodes directly into the backing store, bypassing `add`. Custom encode /
// decode is therefore required so the security verification in `add` runs for
// any entry that enters the log via the serialisation path as well (codex a477800).
//
// Wire format: `{"entries": [<UnifiedAuditEntry>, ...]}` — array sorted by
// entry id (byte-lexicographic) for determinism.

extension UnifiedAuditLog: Codable {

    private enum CodingKeys: String, CodingKey { case entries }

    /// Decode a log from the wire format, validating every entry's
    /// SHA-256 content id on ingress. Forged or corrupted entries are
    /// silently dropped; the caller receives only honest entries.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let entryArray = try container.decode([UnifiedAuditEntry].self, forKey: .entries)
        self.entries = [:]
        for e in entryArray {
            add(e)  // each entry verified via content-id check
        }
    }

    /// Encode the log as a sorted array of entries for determinism and
    /// human readability. The backing dictionary's iteration order is
    /// unspecified; sorting by id gives a stable wire encoding.
    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        let sorted = entries.values.sorted { Self.compareBytes($0.id, $1.id) }
        try container.encode(sorted, forKey: .entries)
    }
}
