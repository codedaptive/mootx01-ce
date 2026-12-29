import Foundation
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML

public enum DistilledRecallCompressionError: Error, Sendable {
    case learnedProviderUnavailable(String)
}
