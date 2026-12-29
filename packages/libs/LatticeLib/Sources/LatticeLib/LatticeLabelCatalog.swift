// LatticeLabelCatalog.swift

import Foundation

public struct LatticeLabelCatalog: Codable, Sendable, Equatable {
    public let catalogID: String
    public let latticeDigest: String
    public let language: String
    public let depth: Int
    public let labels: [LatticeLabel]
    public init(catalogID: String, latticeDigest: String, language: String, depth: Int,
                labels: [LatticeLabel]) {
        self.catalogID = catalogID; self.latticeDigest = latticeDigest
        self.language = language; self.depth = depth
        self.labels = labels.sorted { $0.labelID < $1.labelID }
    }
}
