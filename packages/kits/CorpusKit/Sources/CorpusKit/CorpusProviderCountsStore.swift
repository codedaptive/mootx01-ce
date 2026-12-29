// CorpusProviderCountsStore.swift
//
// Persistence for a trainable embedding provider's INCREMENTALLY-MAINTAINED
// statistics ("counts"): the raw accumulated state a distributional provider
// (RI/LSA) builds from the corpus — vocabulary, document-frequencies,
// co-occurrence counts, RI context vectors — kept as an opaque per-provider
// blob plus two cheap, queryable trigger columns.
//
// The opaque counts are ADDITIVE provider statistics. Standalone CorpusKit may
// publish that blob at bounded ingest/reindex boundaries. Attached GLK keeps the
// published blob frozen between provider publications and records only compact
// canonical-content references; it never copies GLK Drawer text into this lane.
// The independently updated integer anchors let the governor observe durable
// growth without rewriting or decoding an estate-scale blob for every change.
//
// ## Schema (one row per (modelID, modelVersion))
//   corpus_provider_counts (
//     model_id      TEXT NOT NULL,
//     model_version TEXT NOT NULL,
//     counts        BLOB NOT NULL,    -- opaque per-provider serialized counts
//     doc_count     INTEGER NOT NULL, -- durable monotonic document anchor
//     vocab_size    INTEGER NOT NULL, -- durable monotonic vocabulary anchor
//     updated_at    TEXT NOT NULL,    -- ISO8601 (schema invariant); never REAL
//     ext           JSON NULL         -- nullable entity ext slots forward-compat slot
//   )  PRIMARY KEY (model_id, model_version)
//
// ## Why each column
//   - model_id / model_version: counts are valid only for the exact provider
//     that accumulated them — keyed identically to the basis row and to every
//     vector row.
//   - counts: the raw accumulated state, serialized by the provider itself
//     (the provider owns the byte format, exactly as it owns the basis blob).
//     BLOB, not TEXT — raw little-endian bytes.
//   - doc_count / vocab_size: durable growth-trigger anchors, committed in the
//     same transaction as attached reference admission. Between publications
//     they intentionally describe the maintained live state, not merely the
//     frozen `counts` blob. INTEGER, not a Bool — there are no Bool stored
//     columns in this schema (schema-invariants rule). The reference rows'
//     subsumed marker is likewise no Bool: it is carried in their `ext` slot
//     and held in memory as the `PersistedCountsReference.flags` Int64 bitmap.
//   - updated_at: WHEN the counts were last persisted. TEXT ISO8601 per the
//     schema invariant; the caller's `now`, never Date() in the engine.
//
// The table is NOT append-only: each incremental update UPSERTs the row in place,
// so a provider key always resolves to its single current counts row.
//
// Layering: CorpusKit core; depends only on PersistenceKit + SubstrateTypes,
// exactly like BasisStore. It never imports CorpusKitProviders. Runtime counts
// bytes remain opaque; the explicit retired-counts upgrade alone validates its
// frozen historical ownership predicate in RetiredCountsUpgrade.swift.
//
// The store's operations are in the CorpusProviderCountsStore+*.swift extensions.

import Foundation
import PersistenceKit

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// This store persists and returns opaque counts bytes produced by the
// provider's own serializer. It computes nothing — no tokenization, no
// factorization, no statistics. Those live in the providers
// (CorpusKitProviders) and SubstrateML.
// ─────────────────────────────────────────────────────────────────

/// Storage for a trainable embedding provider's maintained counts.
///
/// One row per (modelID, modelVersion). `upsert` writes/replaces it; `load`
/// reads the full row; `growthAnchor` also reads the full row, keeps only the
/// doc/vocab counts for the retrain trigger, and does not deserialise the counts
/// blob; `deleteAll` wipes every row as part of
/// `Corpus.destroyRecallIndex()`. The store interprets none of the bytes.
public actor CorpusProviderCountsStore {

    let storage: any Storage
    static let subsumedReferenceExt =
        Data(#"{"kind":"subsumed"}"#.utf8)

    /// Canonical ASCII JSON. Term identities are lowercase SHA-256 hex, so no
    /// JSON escaping or cross-runtime Unicode policy can alter persisted bytes.
    static func growthReferenceExt(_ terms: [String]) -> Data? {
        let sorted = Array(Set(terms.filter { term in
            term.utf8.count == 64 && term.utf8.allSatisfy {
                ($0 >= 48 && $0 <= 57) || ($0 >= 97 && $0 <= 102)
            }
        })).sorted()
        guard !sorted.isEmpty else { return nil }
        let quoted = sorted.map { "\"\($0)\"" }.joined(separator: ",")
        return Data("{\"kind\":\"growth\",\"terms\":[\(quoted)]}".utf8)
    }

    public init(storage: any Storage) {
        self.storage = storage
    }
}
