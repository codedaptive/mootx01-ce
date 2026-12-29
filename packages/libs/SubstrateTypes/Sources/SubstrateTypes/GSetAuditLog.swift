// GSetAuditLog.swift
//
// Grow-only set CRDT audit log per cookbook § 5.1.
//
// The audit log is the substrate's source of truth. Visible
// drawer state is a projection over the log; the log itself is
// append-only and CRDT-merge-safe.
//
// G-Set (grow-only set) semantics: entries can be added but
// never removed. Two replicas merge their G-Sets via set union
// and converge to the same state regardless of message order
// (cookbook § 5.4 convergence proof).
//
// Each entry carries:
//   - HLC timestamp (cookbook § 5.2) for total ordering
//   - Verb (`AuditVerb`) saying what mutation occurred
//   - Row ID + before/after field deltas
//   - Provenance (origin of the mutation)
//
// CRDT join operator: set union over entries keyed by content-hash
// `id` (SHA-256 over wire fields). Idempotent because identical
// entries deduplicate; commutative and associative because set
// union is. Projection over the joined set is deterministic
// because (HLC, id) orders entries even when clocks are equal.

import Foundation

/// G-Set audit log. Pure CRDT semantics: only `add` and `merge`
/// mutate; everything else reads.
public struct GSetAuditLog: Sendable, Codable {

    /// Backing store keyed by content hash for O(1) dedupe.
    private(set) public var entries: [[UInt8]: AuditEntry]

    /// Creates a log from entries. A later entry with the same id replaces
    /// an earlier one and does not throw. This is the known divergence
    /// BUG K-515 (R-164 item 2): unlike `add` and `merge`, which reject
    /// same-id entries with different content, the constructor keeps the
    /// last entry. The signature is held pending a coordination decision
    /// (SPEC § 7).
    public init(entries: [AuditEntry] = []) {
        var store: [[UInt8]: AuditEntry] = [:]
        for e in entries {
            store[e.id] = e
        }
        self.entries = store
    }

    // MARK: - Codable
    //
    // The wire format is `{"entries": [...]}`
    // — an array of AuditEntry sorted by `id` byte-lex for
    // determinism. The internal Dictionary keying is an O(1)-dedup
    // optimization and is not part of the wire format. Swift's
    // default Codable for `[[UInt8]: AuditEntry]` produces an
    // array-of-alternating-key-value-pairs encoding which is both
    // ugly and not the conceptually-correct G-Set representation
    // (a Set, encoded over the wire as a sorted array).

    private enum CodingKeys: String, CodingKey { case entries }

    // SECURITY NOTE: Duplicate ids must have identical content. This checks
    // collisions, not hash authenticity: ids are writer-supplied and this
    // layer has no SHA-256. Peer ingress must verify the content hash.
    /// Decodes `{"entries": [...]}`, deduplicating identical entries and
    /// rejecting same-id/different-content entries with a decoding error.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        let entryArray = try container.decode([AuditEntry].self, forKey: .entries)
        var log = GSetAuditLog()
        do {
            for entry in entryArray {
                try log.add(entry)
            }
        } catch {
            throw DecodingError.dataCorruptedError(forKey: .entries, in: container,
                debugDescription: "Audit entries share an id with different content")
        }
        self = log
    }

    /// Encodes as `{"entries": [...]}`, with entries sorted by `id`.
    public func encode(to encoder: Encoder) throws {
        var container = encoder.container(keyedBy: CodingKeys.self)
        let sorted = entries.values.sorted {
            $0.id.lexicographicallyPrecedes($1.id)
        }
        try container.encode(sorted, forKey: .entries)
    }

    /// Adds an entry; an identical entry is a no-op. Throws `idCollision`
    /// without changing the log if the id already has different content.
    ///
    /// SECURITY NOTE: Compares content for known ids; does not recompute
    /// SHA-256. Peer ingress must verify writer-supplied content hashes.
    public mutating func add(_ entry: AuditEntry) throws(GSetAuditLogError) {
        if let existing = entries[entry.id] {
            guard existing == entry else {
                throw .idCollision(id: entry.id)
            }
            return
        }
        entries[entry.id] = entry
    }

    /// CRDT set union: commutative, associative and idempotent for
    /// nonconflicting entries. Throws `idCollision` atomically on a conflict.
    ///
    /// SECURITY NOTE: Checks every known-id collision before any insertion;
    /// peer ingress remains responsible for content-hash verification.
    public mutating func merge(_ other: GSetAuditLog) throws(GSetAuditLogError) {
        // Validate first for atomicity; id order makes the error deterministic
        // when more than one incoming id has conflicting content.
        for (id, entry) in other.entries.sorted(by: { $0.key.lexicographicallyPrecedes($1.key) }) {
            if let existing = entries[id], existing != entry {
                throw .idCollision(id: id)
            }
        }
        for (id, entry) in other.entries where entries[id] == nil {
            entries[id] = entry
        }
    }

}

// MARK: - Convergence proof sketch (cookbook § 5.4)
//
// Assumption: each shared id identifies identical content on both replicas.
// Lemma: For any two replicas R1 and R2 of an estate with audit
// logs G1 and G2, after exchanging messages until quiescent, both
// hold identical state.
//
// Proof:
//   1. G-Set merge is set union of entries by content hash.
//   2. Set union is commutative, associative, and idempotent.
//   3. After quiescence, G1 = G2 = G1 ∪ G2 (every entry from
//      either replica is in both, dedupes by id).
//   4. Projection over G is deterministic: orderedEntries yields
//      a total (HLC, byte-lex id) order, applied to a fresh state.
//   5. Two replicas projecting the same G in the same order
//      produce the same state.   ∎
//
// Entry ids supply a byte-lex tie-break for equal HLC triples.
// The proof also relies on three properties of HLC:
//   - causality:  if A causally precedes B, HLC(A) < HLC(B)
//   - total order: any two HLCs compare unambiguously
//   - stable node IDs: the caller fixes each node ID; LocusKit derives
//     it from the manifest estate_uuid, making the tiebreaker stable
