import Foundation

public protocol HostedPairScorer: Sendable {
    func score(query: String, passages: [String]) async throws -> [Float]
    func hostedPlacement() async -> HostedPlacement?
    func isDead() async -> Bool
}
