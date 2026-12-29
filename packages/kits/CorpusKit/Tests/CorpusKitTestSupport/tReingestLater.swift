import Foundation

/// A second re-ingest instant, after `tReingest`. A whole second, so its Unix-epoch
/// milliseconds are exact.
public let tReingestLater = Date(timeIntervalSince1970: 1_800_000_400)
