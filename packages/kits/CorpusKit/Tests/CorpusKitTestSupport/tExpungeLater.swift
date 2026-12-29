import Foundation

/// A second expunge instant, after `tExpunge`. A whole second, so its Unix-epoch
/// milliseconds are exact.
public let tExpungeLater = Date(timeIntervalSince1970: 1_800_000_200)
