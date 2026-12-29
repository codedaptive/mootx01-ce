extension DreamingPolicy {
    public func remAlphaRewardWindowSinceMs(nowEpochMs: Int64) -> Int64 {
        let tick = Int64(tickIntervalMs)
        let (since, overflow) = nowEpochMs.subtractingReportingOverflow(tick)
        guard overflow else { return since }
        return tick < 0 ? Int64.max : Int64.min
    }
}
