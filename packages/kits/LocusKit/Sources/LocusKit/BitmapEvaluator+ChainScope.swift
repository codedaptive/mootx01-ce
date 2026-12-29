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
    /// The explicit id scope a chain names: the union of every `.idIn` set
    /// found at the top level or inside an `.all`, never inside an `.any` or a
    /// `.not`, where it would not bound the result. Ids are lowercased so the
    /// scope matches either UUID spelling. Nil when the chain names none.
    /// The recall candidate load is scope-first under it (spec B-11b).
    static func idScope(_ chain: [Filter]) -> Set<String>? {
        var ids: Set<String>? = nil
        func walk(_ fs: [Filter]) {
            for f in fs {
                switch f {
                case .idIn(let set):
                    ids = (ids ?? []).union(set.map { $0.lowercased() })
                case .all(let inner): walk(inner)
                default: break
                }
            }
        }
        walk(chain)
        return ids
    }

    /// The wing (and room, when one is named beside it) a chain scopes to:
    /// the first `.inWing` found at the top level or inside an `.all`, never
    /// inside an `.any` or a `.not`, where it would not bound the result. The
    /// recall candidate load is scope-first under it (spec B-11a).
    static func wingScope(_ chain: [Filter]) -> (wing: String, room: String?)? {
        var wing: String? = nil
        var room: String? = nil
        func walk(_ fs: [Filter]) {
            for f in fs {
                switch f {
                case .inWing(let w): if wing == nil { wing = w }
                case .inRoom(let r): if room == nil { room = r }
                case .all(let inner): walk(inner)
                default: break
                }
            }
        }
        walk(chain)
        guard let wing else { return nil }
        return (wing: wing, room: room)
    }

    /// Whether the chain carries any content-tier predicate (`.contentMatches`
    /// or a composition containing one). When true the recall path must load
    /// drawers at `.full` hydration so the content body is available for the
    /// substring match. When false the no-blob `.structured` projection is
    /// sufficient — the bitmap and structured tiers have no need for the blob.
    ///
    /// This is the per-query hydration decision: loading content blobs for
    /// every drawer on every unfiltered query is O(N_blob) data transferred
    /// out of storage; skipping it when no content predicate is present
    /// eliminates the dominant per-query I/O cost on large estates.
    static func chainHasContentPredicate(_ chain: [Filter]) -> Bool {
        chain.contains { isContentFilter($0) }
    }

    /// Whether the chain carries any structured-tier predicate that
    /// requires a `nodeNames` lookup (`.inRoom`, `.inWing`, or a
    /// composition containing one). When true the recall path must
    /// resolve wing/room names from the node tree before calling
    /// `evaluate` so the structured tier can apply the filter.
    /// When false the default `nodeNames: [:]` suffices.
    static func chainHasStructuredNameFilter(_ chain: [Filter]) -> Bool {
        chain.contains { isStructuredNameFilter($0) }
    }

    private static func isStructuredNameFilter(_ f: Filter) -> Bool {
        switch f {
        case .inRoom, .inWing:
            return true
        case .all(let fs), .any(let fs):
            return fs.contains { isStructuredNameFilter($0) }
        case .not(let inner):
            return isStructuredNameFilter(inner)
        default:
            return false
        }
    }
}
