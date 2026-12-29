import Foundation

/// A predicted-next memory: the target drawer id and how many tunnels
/// lead to it from the anchor.
public struct Successor: Sendable, Equatable, Codable {
    public let id: String
    public let weight: Int
    public init(id: String, weight: Int) {
        self.id = id
        self.weight = weight
    }
}
