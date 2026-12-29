// LatticeScoreCoverage.swift

import Foundation

public struct LatticeScoreCoverage: Codable, Sendable, Equatable {
    public let requestedLabels: Int
    public let coveredLabelIDs: [String]
    public let inputTruncated: Bool
    public init(requestedLabels: Int, coveredLabelIDs: [String], inputTruncated: Bool) {
        self.requestedLabels = requestedLabels
        self.coveredLabelIDs = coveredLabelIDs.sorted()
        self.inputTruncated = inputTruncated
    }
}
