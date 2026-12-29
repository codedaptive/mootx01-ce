import Foundation

extension DreamingPolicy {
    public func remAlphaRewardWindowSince(now: Date) -> Date {
        Date(timeIntervalSince1970: Double(remAlphaRewardWindowSinceMs(now: now)) / 1000)
    }
}
