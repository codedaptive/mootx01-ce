// LatticeScoreRequest.swift

import Foundation

public struct LatticeScoreRequest: Sendable {
    public let sourceRevision: String
    public let text: String
    public let currentCode: String
    public let catalog: LatticeLabelCatalog
    public let keep: Int
    public let workBudget: Int
    public init(sourceRevision: String, text: String, currentCode: String,
                catalog: LatticeLabelCatalog, keep: Int, workBudget: Int) {
        self.sourceRevision = sourceRevision; self.text = text; self.currentCode = currentCode
        self.catalog = catalog; self.keep = keep; self.workBudget = workBudget
    }
}
