import Foundation
import LocusKit
import SubstrateML

/// Per-lane bookkeeping. `fetched` is what the lane kept after its
/// fetch cap (K / 2K / 3K); `returned` is the section length;
/// `promotedAway` counts fetched findings removed because the same
/// pair exists at a higher tier; `backfilled` counts returned findings
/// that sat beyond the lane's first `topK` ranks and moved up because
/// earlier findings promoted away.
public struct TierLaneCounts: Sendable, Equatable {
    public let fetched: Int
    public let returned: Int
    public let promotedAway: Int
    public let backfilled: Int

    static let zero = TierLaneCounts(
        fetched: 0, returned: 0, promotedAway: 0, backfilled: 0)
}
