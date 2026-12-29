import Foundation
import LocusKit

/// One estate's contribution to a fan-out recall.
///
/// The fan-out returns the per-estate contributions rather than a
/// flattened drawer list because callers often need to know which
/// estate produced which rows (audit, debugging, scoring per-estate
/// relevance). Aggregation into a single list is a one-liner on the
/// caller side if needed.
public struct EstateRecallContribution: Sendable {

    /// The handle that produced this contribution.
    public let handle: EstateHandle

    /// Drawers recalled from the estate. Hydration follows the
    /// `RecallFrame.hydrationLevel` the caller supplied; the
    /// coordinator does not re-hydrate.
    public let drawers: [Drawer]
}
