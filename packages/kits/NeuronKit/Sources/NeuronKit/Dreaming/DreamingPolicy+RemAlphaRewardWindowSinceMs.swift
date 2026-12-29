import Foundation
import SubstrateTypes

extension DreamingPolicy {
    public func remAlphaRewardWindowSinceMs(now: Date) -> Int64 {
        remAlphaRewardWindowSinceMs(nowEpochMs: EpochMillis.from(now))
    }
}
