import Foundation
import LocusKit

/// Cap on the number of qid-pending drawers the maintenance daemon picks
/// up in a single retry batch. Caps the batch the daemon retries per
/// cycle, not the scan under it. 64 drawers per cycle is sufficient
/// for normal estates; large estates with many pending drawers converge
/// over successive cycles.
public let QID_RETRY_SCAN_CAP: Int = 64
