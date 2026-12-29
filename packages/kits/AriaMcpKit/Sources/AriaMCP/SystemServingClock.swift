import ServingLib

public struct SystemServingClock: ServingClock {
    public init() {}

    public func now() -> ContinuousClock.Instant {
        ContinuousClock.now
    }
}
