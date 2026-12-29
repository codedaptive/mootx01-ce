import Foundation
import SubstrateML
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

extension BitmapEvaluator {
    // MARK: - Container pruning (§ 7.9.4 step 1)

    /// Whether the chain carries any filter that container pruning can
    /// act on. When false no container can be excluded, so the recall
    /// path scans the corpus directly and pays no per-container fetch
    /// overhead for the common threshold-only chain.
    static func chainHasPrunableFilter(_ chain: [Filter]) -> Bool {
        chain.contains { filterIsPrunable($0) }
    }

    private static func filterIsPrunable(_ filter: Filter) -> Bool {
        switch filter {
        case .hasFeatureFlag:
            return true
        case .all(let fs), .any(let fs):
            return fs.contains { filterIsPrunable($0) }
        case .not(let f):
            return filterIsPrunable(f)
        default:
            return false
        }
    }

    /// Whether a container might hold a row that satisfies the chain,
    /// given its OR fingerprint. Returns false only when the chain
    /// provably cannot be satisfied by any row in the container. Sound,
    /// because the OR covers every active row, so a set bit absent from
    /// the OR is absent from every row.
    static func containerSurvives(chain: [Filter],
                                  fingerprint: ContainerFingerprint) -> Bool {
        !chain.contains { containerProvablyExcludes($0, fingerprint) }
    }

    /// Whether the fingerprint proves no row can satisfy this filter.
    /// Only set-bit filters yield a proof: a required bit absent from
    /// the OR is absent from every row. Threshold and value filters
    /// cannot be decided from an OR, so they never exclude a container.
    private static func containerProvablyExcludes(
        _ filter: Filter, _ fp: ContainerFingerprint
    ) -> Bool {
        switch filter {
        case .hasFeatureFlag(let f):
            // Matches when (op & f.rawValue) != 0, so no row can match
            // when the operational OR shares no bit with the flag set.
            return (fp.operational & f.rawValue) == 0
        case .all(let fs):
            // Conjunction: excluded if any conjunct is unsatisfiable.
            return fs.contains { containerProvablyExcludes($0, fp) }
        case .any(let fs):
            // Disjunction: excluded only if every disjunct is unsatisfiable.
            return !fs.isEmpty && fs.allSatisfy { containerProvablyExcludes($0, fp) }
        default:
            // not(...), threshold, value, and structured filters give no
            // sound exclusion from an OR fingerprint.
            return false
        }
    }
}
