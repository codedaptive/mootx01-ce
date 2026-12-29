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
    // MARK: - Structured-tier evaluation (§ 7.9.4 step 3)

    static func evaluateStructuredTier(
        chain: [Filter], drawer: Drawer,
        nodeNames: [String: (wing: String, room: String)]
    ) -> Bool {
        chain.allSatisfy { evaluateStructured($0, drawer: drawer, nodeNames: nodeNames) }
    }

    /// Classifier — does `f` (or any of its children) name a
    /// structured-tier concern? Used by the composition cases below
    /// so a `.not(.bitmapFilter)` does not flip to `false` here at
    /// the structured tier. Composition cases that contain no
    /// structured child pass at this tier — the bitmap tier and
    /// content tier handle the children they care about.
    static func isStructuralFilter(_ f: Filter) -> Bool {
        switch f {
        case .inRoom, .inWing, .lineageID, .createdAfter, .createdBefore,
             .eventAfter, .eventBefore,
             .latticeAnchor, .latticeUnder, .wikidataConcept, .idIn:
            return true
        case .all(let fs), .any(let fs):
            return fs.contains(where: isStructuralFilter)
        case .not(let inner):
            return isStructuralFilter(inner)
        default:
            return false
        }
    }

    static func evaluateStructured(
        _ filter: Filter, drawer: Drawer,
        nodeNames: [String: (wing: String, room: String)]
    ) -> Bool {
        let names = nodeNames[drawer.parentNodeId] ?? (wing: "", room: "")
        switch filter {
        case .inRoom(let r):        return names.room == r
        case .inWing(let w):        return names.wing == w
        case .lineageID(let l):     return drawer.lineageID == l
        case .createdAfter(let d):  return drawer.filedAt > d
        case .createdBefore(let d): return drawer.filedAt < d
        // Event-time bounds are INCLUSIVE (window semantics), unlike the
        // strict createdAfter/Before pair: a drawer whose eventTime equals
        // a window edge is inside the window.
        case .eventAfter(let d):    return drawer.eventTime >= d
        case .eventBefore(let d):   return drawer.eventTime <= d
        case .latticeAnchor(let a): return drawer.udcCode == a.udcCode
        case .latticeUnder(let p):  return drawer.udcCode.hasPrefix(p)
        // Identity scope: either UUID spelling matches (the set is compared
        // lowercased on both sides; see `Filter.idIn`).
        case .idIn(let ids):        return ids.contains(drawer.id) || ids.contains { $0.lowercased() == drawer.id.lowercased() }
        case .wikidataConcept(let q):
            // Match either the primary Q-ID or any secondary in the
            // comma-separated `wikidataQidsSecondary` field. The
            // secondary field is stored as a flat comma-joined string
            // (no whitespace) so a substring match against
            // `,Q-padded,` is safe; for the lead and trailing edge we
            // wrap the field in commas to avoid a `Q1` false-match
            // inside `Q11`.
            if drawer.wikidataQID == q { return true }
            guard let secondary = drawer.wikidataQidsSecondary else { return false }
            return (",\(secondary),").contains(",\(q),")

        // Composition cases evaluate ONLY their structurally-relevant
        // children. A child like `.trustworthy` is a bitmap-tier
        // concern; at the structured tier it is a no-op rather than a
        // pass that `.not` would flip to a false exclusion.
        case .all(let fs):
            return fs
                .filter(isStructuralFilter)
                .allSatisfy { evaluateStructured($0, drawer: drawer, nodeNames: nodeNames) }
        case .any(let fs):
            let structural = fs.filter(isStructuralFilter)
            if structural.isEmpty { return true }
            return structural.contains { evaluateStructured($0, drawer: drawer, nodeNames: nodeNames) }
        case .not(let f):
            if isStructuralFilter(f) { return !evaluateStructured(f, drawer: drawer, nodeNames: nodeNames) }
            return true

        default: return true  // bitmap and content cases pass at this tier
        }
    }
}
