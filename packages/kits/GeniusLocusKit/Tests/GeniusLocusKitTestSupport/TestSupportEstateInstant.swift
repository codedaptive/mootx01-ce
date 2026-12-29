import Foundation

/// The fixed instant the TestSupport estate helpers create, open and file at, so
/// the instants stamped into their estates never come from the wall clock (open
/// with monitoring on still stamps telemetry with `Date()`). Public so a test target that
/// imports GeniusLocusKitTestSupport can open its own estates at the same instant.
public let testSupportEstateInstant = Date(timeIntervalSince1970: 1_700_000_000)
