import Foundation

public protocol HostedSpanEncoder: Sendable {
    func encode(_ texts: [String], as kind: HostedTextKind) async throws -> [[Float]]
    func hostedPlacement() async -> HostedPlacement?
    func isDead() async -> Bool
}
