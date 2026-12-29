// ContradictionHuntReport.swift — one hunt pass's outcome, and the hunt pass it
// reports (`huntContradictions`, GeniusLocusKit+huntContradictions.swift).
//
//
// The contradiction hunter's core pass — dreaming's content-driven
// phase and the engine behind the on-demand `moot_hunt_contradictions`
// sweep. One implementation, three surfaces: the standing
// `ContradictionScoutSignal` (resident cadence), the DreamingDaemon
// THETA phase, and the ARIA tools (`moot_dream` sweep +
// `moot_hunt_contradictions`).
//
// Shape: sample up to `probeLimit` of the newest vector-indexed item
// IDs, generate candidate pairs for each probe, canonicalize +
// deduplicate them, then run the SubstrateML `ConflictCue` screen over
// the pair's hydrated content. The retrieval half (probe sampling +
// two-lane candidate generation) is factored into
// `contradictionCandidatePairs(in:modelID:probeLimit:proximityThreshold:)`
// so the tiered contradiction search
// (Brain/GeniusLocusKit+tieredContradictionSearch.swift) shares the SAME single
// retrieval pass — never a second parallel path over the estate.
// Candidate generation runs in three lanes:
//
//   Lane 1 (drawer-keyed) — binary Hamming kNN over the caller's
//     `modelID`, for bespoke/test-planted drawer vectors.
//   Lane 2 (corpus) — the lane a production estate populates. Candidates
//     come from the corpus's persistent BM25 inverted index
//     (`bm25TopKBySource`), NOT vectors (see `huntBM25CandidateK`).
//   Lane 3 (chest-mates) — behind `chest_contradiction_candidates`.
//
// The screen over each surviving candidate:
//
//   strong cue  (score ≥ ConflictCue.strongThreshold)  →  capture a
//     `contradicts` tunnel with lifecycle `.proposed`, originClass
//     `.derived` — reviewable via `respondToTunnel` and surfaced by
//     `moot_lens_contradiction` as "proposed (agent-derived)".
//   borderline  (borderlineThreshold ≤ score < strong)  →  returned as
//     candidate pairs for the BYOAI client to adjudicate; never
//     persisted by the hunter itself.
//
// Dedup contract: a pair with ANY existing `contradicts` tunnel — in
// any lifecycle, including `.withdrawn` (a rejected review) and
// tombstoned rows — is never proposed again. Rejection is durable.
//
// Sensitivity: the hunt applies the same default ceiling as recall
// (`.sensitivityAtMost(.elevated)`) before content screening or
// snippet generation. Proposed tunnels are then additionally stamped
// by `DrawerStore.addTunnel` with the MAX endpoint sensitivity.
//
// Cost: O(probeLimit) BM25 queries (sub-linear WAND/BMW over posting
// lists, each capped to a bounded query length) + one batched body
// hydration for the surviving candidate pairs — never O(N²) over content.

import Foundation
import LocusKit
import SynapseKit
import SubstrateML

/// One hunt pass's outcome. `vectorStoreAvailable == false` means the
/// estate has no registered VectorStore (semantic indexing not wired) —
/// the pass is a no-op, reported honestly rather than as a silent zero.
public struct ContradictionHuntReport: Sendable {
    public let vectorStoreAvailable: Bool
    public let probesScanned: Int
    public let pairsScreened: Int
    public let proposed: [ProposedContradiction]
    public let borderline: [BorderlineContradiction]
    /// Pairs skipped because a `contradicts` tunnel already exists
    /// between them (any lifecycle — includes rejected reviews).
    public let deduplicated: Int
}
