import GeniusLocusKit
import LocusKit

extension ToolDispatcher {
    /// `true` if `chain` already constrains sensitivity in any way — an
    /// exact `.sensitivity` match, an explicit `.sensitivityAtMost`
    /// ceiling (whether from the caller's own `filter` argument or
    /// injected by the sensitivity-grant ceiling), or one nested inside
    /// `.all`/`.any`/`.not`. Mirrors LocusKit `BitmapEvaluator`'s private
    /// `isBitmapSensitivityFilter` classifier — kept as a small local
    /// duplicate rather than exposing that private substrate function,
    /// since this ARIA-boundary use is "should I inject the grant
    /// ceiling", a different question from BitmapEvaluator's own "should
    /// I insert my default" (this function runs BEFORE that one; an ARIA
    /// caller that already has a sensitivity constraint should not also
    /// get a grant-ceiling appended on top of it, which would AND two
    /// constraints together in a caller-surprising way).
    static func isSensitivityFilter(_ f: Filter) -> Bool {
        switch f {
        case .sensitivity, .sensitivityAtMost:
            return true
        case .all(let fs), .any(let fs):
            return fs.contains(where: isSensitivityFilter)
        case .not(let inner):
            return isSensitivityFilter(inner)
        default:
            return false
        }
    }
}
