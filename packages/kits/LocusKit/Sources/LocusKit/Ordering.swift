import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

// MARK: - Ordering

/// Result ordering for recall. Per spec § 7.8.3.
///
/// Relevance ordering (`byRelevanceDesc`) is not a case of this enum.
/// Relevance requires the vector index from SynapseKit; LocusKit is a
/// bitmap-filter engine with no scoring signal. Callers that need
/// relevance-ranked results must go through GLK RecallDirector's scored
/// lane (NeuronKit/HybridRecall), which composes SynapseKit on top of
/// LocusKit. A case here would return input order under a relevance label,
/// so an honest API leaves it out: it must either implement the behaviour
/// or have no such case.
public enum Ordering: Sendable {
    /// Newest event first (event time, never saved time).
    case byEventTimeDesc
    /// Oldest event first.
    case byEventTimeAsc
    /// Lexicographic ascending by `room`.
    case byRoomAsc
}
