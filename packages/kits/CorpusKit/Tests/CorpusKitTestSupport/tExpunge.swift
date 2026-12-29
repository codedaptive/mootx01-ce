import Foundation

/// The expunge instant, after `tIngest`. A whole second, so its Unix-epoch
/// milliseconds are exact.
public let tExpunge = Date(timeIntervalSince1970: 1_800_000_100)
