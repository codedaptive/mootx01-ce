import Foundation
import LocusKit
import NeuronKit

extension SessionHybridFusion {

    // MARK: - Temporal window extraction

    /// Extract a (start, end) session window from the filter chain.
    ///
    /// Returns `nil` when the filter chain contains no temporal bounds,
    /// meaning the temporal boost mechanism is inactive for this call.
    /// Only `createdAfter` and `createdBefore` contribute; all other filter
    /// cases are ignored. The window is half-open: [start, end) with nil
    /// meaning "no bound" on either side.
    ///
    /// - Parameter filter: The top-level filter passed in ShapedRecall.Input.
    static func extractTemporalWindow(
        from filter: Filter
    ) -> (start: Date?, end: Date?)? {
        var start: Date? = nil
        var end: Date? = nil
        extractBounds(from: filter, start: &start, end: &end)
        guard start != nil || end != nil else { return nil }
        return (start, end)
    }

    /// Recursive helper that walks the filter tree collecting temporal bounds.
    private static func extractBounds(
        from filter: Filter,
        start: inout Date?,
        end: inout Date?
    ) {
        switch filter {
        case .createdAfter(let date):
            // Take the latest lower bound when multiple createdAfter appear.
            if let existing = start {
                start = date > existing ? date : existing
            } else {
                start = date
            }
        case .createdBefore(let date):
            // Take the earliest upper bound when multiple createdBefore appear.
            if let existing = end {
                end = date < existing ? date : existing
            } else {
                end = date
            }
        case .all(let children):
            for child in children { extractBounds(from: child, start: &start, end: &end) }
        case .any(let children):
            // OR children contribute bounds the same way, so the result is the
            // tightest window, not a union.
            for child in children { extractBounds(from: child, start: &start, end: &end) }
        case .not:
            // NOT inverts the meaning; skip temporal extraction inside NOT.
            break
        default:
            break
        }
    }
}
