import Foundation

/// Fixed capture instant for drawers the transfer tests file, keeping runs deterministic.
/// A transfer test that captures at it also runs its transfer calls at it.
public let transferDrawerCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)
