import Foundation
import SubstrateTypes
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib

/// How firmly the fact is asserted. Per spec § 5.6. Contiguous
/// encoding; 4 used, 4 reserved within the 3-bit field.
///
/// `.asserted` is the default (the extractor stands behind the
/// triple). `.inferred` marks derived facts that did not appear
/// verbatim in the source. `.hypothesized` is provisional and
/// downgrades retrieval weight. `.contradicted` records that another
/// fact disputes this one without retracting either — the resolution
/// happens at retrieval time.
public enum KGAssertionKind: Int, Sendable, Codable {
    case asserted = 0
    case inferred = 1
    case hypothesized = 2
    case contradicted = 3
}
