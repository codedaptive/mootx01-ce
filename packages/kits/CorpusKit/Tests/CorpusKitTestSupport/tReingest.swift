import Foundation

/// The re-ingest instant, after `tExpungeLater`. A whole second, so its Unix-epoch
/// milliseconds are exact.
public let tReingest = Date(timeIntervalSince1970: 1_800_000_300)
