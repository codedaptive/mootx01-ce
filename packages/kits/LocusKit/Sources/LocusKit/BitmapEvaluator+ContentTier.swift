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
    // MARK: - Content-tier evaluation (§ 7.9.4 step 4)

    static func evaluateContentTier(
        chain: [Filter], drawer: Drawer
    ) throws -> Bool {
        for filter in chain where try !evaluateContent(filter, drawer: drawer) {
            return false
        }
        return true
    }

    /// Classifier — does `f` (or any of its children) name a
    /// content-tier concern? Same role as `isStructuralFilter` at the
    /// content tier; keeps a `.not(.bitmapFilter)` from flipping to
    /// `false` here.
    static func isContentFilter(_ f: Filter) -> Bool {
        switch f {
        case .contentMatches:
            return true
        case .all(let fs), .any(let fs):
            return fs.contains(where: isContentFilter)
        case .not(let inner):
            return isContentFilter(inner)
        default:
            return false
        }
    }

    static func evaluateContent(
        _ filter: Filter, drawer: Drawer
    ) throws -> Bool {
        switch filter {
        case .contentMatches(let s):
            return drawer.content.localizedCaseInsensitiveContains(s)
        // Composition cases evaluate ONLY content-tier children — see
        // the structured tier's matching classifier for the rationale.
        case .all(let fs):
            for f in fs where isContentFilter(f) {
                if try !evaluateContent(f, drawer: drawer) { return false }
            }
            return true
        case .any(let fs):
            let contentChildren = fs.filter(isContentFilter)
            if contentChildren.isEmpty { return true }
            for f in contentChildren {
                if try evaluateContent(f, drawer: drawer) { return true }
            }
            return false
        case .not(let f):
            if isContentFilter(f) { return try !evaluateContent(f, drawer: drawer) }
            return true
        default:
            return true  // bitmap and structured cases pass at this tier
        }
    }
}
