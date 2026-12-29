import Foundation

/// One associated memory: the drawer the walk reached and its activation
/// (the fraction of walk steps that landed there). Strongest first. NeuronKit
/// returns integer node indices, and this recipe relabels them to drawer ids.
public struct Association: Sendable, Equatable, Codable {
    public let drawerID: String
    public let activation: Double
    public init(drawerID: String, activation: Double) {
        self.drawerID = drawerID
        self.activation = activation
    }
}
