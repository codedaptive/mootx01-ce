import Foundation

/// The contradiction scout's `filedAfter` bound: the previous fire's time, else `now` minus `lookback`.
func scoutFiledAfter(now: Date, previousFire: Date?, lookback: TimeInterval) -> Date {
    previousFire ?? now.addingTimeInterval(-lookback)
}
