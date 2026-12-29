import Foundation

public struct FactSourceContext: Codable, Equatable, Sendable {
    public let sourceID: String
    public let sourceRevision: String
    public let currentState: FactSourceState
    public let visibleSuccessorIDs: [String]
    public let sourceTimestamp: Date
    public let evidenceAvailable: Bool

    public init(sourceID: String, sourceRevision: String, currentState: FactSourceState,
                visibleSuccessorIDs: [String], sourceTimestamp: Date, evidenceAvailable: Bool) {
        self.sourceID = sourceID
        self.sourceRevision = sourceRevision
        self.currentState = currentState
        self.visibleSuccessorIDs = visibleSuccessorIDs
        self.sourceTimestamp = sourceTimestamp
        self.evidenceAvailable = evidenceAvailable
    }
}
