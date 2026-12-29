public protocol ServingClock: Sendable {
    func now() -> ContinuousClock.Instant
}
