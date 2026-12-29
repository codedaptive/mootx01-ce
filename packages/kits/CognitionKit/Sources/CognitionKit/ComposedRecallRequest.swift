import Foundation
import GeniusLocusKit
import LocusKit

/// One composed recall as the recipe runs it: the wire configuration, the
/// recall filter the caller built (lifecycle plus the `as_of` bound as
/// `Filter.eventBefore`), and the `as_of` instant a `timeWindow` threshold
/// measures from (nil when the caller has none), and the caller's instant the
/// GLK reads run at.
public struct ComposedRecallRequest: Sendable {
    /// The wire configuration.
    public let config: ComposedRecallConfig
    /// The filter every search source, the bound and the hydration apply.
    public let filter: LocusKit.Filter
    /// The `as_of` instant; required by a `timeWindow` threshold.
    public let asOf: Date?
    public let now: Date

    /// A request whose GLK reads run at `now`, the caller's instant.
    public init(config: ComposedRecallConfig, filter: LocusKit.Filter, asOf: Date?, now: Date) {
        self.config = config
        self.filter = filter
        self.asOf = asOf
        self.now = now
    }
}
