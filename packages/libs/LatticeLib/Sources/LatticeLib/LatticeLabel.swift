// LatticeLabel.swift

import Foundation

/// Filing labels belong to the FDC task. Their IDs never overlap a fact shape.
public struct LatticeLabel: Codable, Sendable, Equatable {
    public let code: String
    public let labelID: String
    public let descriptiveText: String
    public let hierarchyPath: [String]
    public init(code: String, labelID: String, descriptiveText: String, hierarchyPath: [String]) {
        self.code = code; self.labelID = labelID; self.descriptiveText = descriptiveText
        self.hierarchyPath = hierarchyPath
    }
}
