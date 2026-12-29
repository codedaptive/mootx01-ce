
import Foundation
import LocusKit
import SynapseKit
import SubstrateML

/// A pair the screen found suspicious but below the auto-propose bar —
/// the agent-adjudication feed. Snippets are capped so a tool response
/// carrying many candidates stays bounded.
public struct BorderlineContradiction: Sendable, Equatable {
    public let sourceDrawerID: String
    public let targetDrawerID: String
    public let cueKind: String
    public let score: Float
    public let sourceSnippet: String
    public let targetSnippet: String
}
