import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Explicit assisted recipes preserve the ordinary source retrieval path and
/// report fallback instead of pretending an unavailable derived space ran.
public struct AssistedRecallReceipt: Codable, Sendable {
    public let preset: String
    public let status: String
    public let fallback: String
    public let readReceipt: SignalReadReceipt?
}
