import Foundation

/// A compute unit a hosted model runs on, in ladder order; the raw values are
/// the wire's spelling.
public enum ModelComputeUnit: String, Sendable, Equatable, Codable, CaseIterable {
    case neuralEngine = "neural-engine"
    case gpu
    case cpu
}
