public protocol QueueClaimGate: Sendable {
    func mayClaim() async -> Bool
}
