import Foundation
import SynapseKit

public struct ScopedLSARead: Sendable {
    public let generation: String
    public let modelID: String
    public let dimensions: Int
    public let matches: [VectorMatch]
}
