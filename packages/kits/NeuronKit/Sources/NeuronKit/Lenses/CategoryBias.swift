// CategoryBias.swift
//
// One category's representation bias, returned by `NeuronKit.representationBias` (Bias.swift).

import Foundation

/// One category's representation bias: its estate share, reference share, and
/// the signed difference. Positive = over-represented; negative = avoided.
public struct CategoryBias: Sendable, Equatable, Codable {
    public let label: String
    public let estateShare: Double
    public let referenceShare: Double
    public let bias: Double            // estateShare − referenceShare
    public init(label: String, estateShare: Double, referenceShare: Double, bias: Double) {
        self.label = label
        self.estateShare = estateShare
        self.referenceShare = referenceShare
        self.bias = bias
    }
}
