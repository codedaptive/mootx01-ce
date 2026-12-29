
import Foundation
import LocusKit
import SynapseKit
import SubstrateML

/// One retrieval pass's candidate output — the shared front half of the
/// lexical contradiction surfaces (`huntContradictions` and
/// `tieredContradictionSearch`). Carrying `vectorStoreAvailable`
/// distinct from "no probes" keeps the hunter's honest no-op reporting intact.
internal struct ContradictionCandidateSet: Sendable {
    /// False when the estate has no registered VectorStore (semantic
    /// indexing not wired) — the pass is a no-op, reported honestly
    /// rather than as a silent zero.
    let vectorStoreAvailable: Bool
    /// The probe sample actually scanned (recency-ordered item IDs).
    let probeIDs: [String]
    /// Canonicalized (min, max) drawer-ID pairs, within-pass
    /// deduplicated. Order follows probe/lane iteration and is NOT
    /// deterministic across processes (lane 2's probe-ID set fold);
    /// consumers that need a stable order must sort on their own key —
    /// the tiered search ranks on (score, pairKey) for exactly this
    /// reason.
    let pairs: [(a: String, b: String)]
}
