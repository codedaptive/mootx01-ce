// One attributed evidence block for learned compression.

import Foundation

public struct AttributedEvidenceBlock: Sendable, Equatable {
    public let sourceID: String
    public let sourceRevision: String
    public let text: String
    public let originalSpans: [EvidenceSpan]
    public let attribution: String
    public let protectedSpans: [EvidenceSpan]
    public init(sourceID: String, sourceRevision: String, text: String,
                originalSpans: [EvidenceSpan] = [], attribution: String,
                protectedSpans: [EvidenceSpan] = []) {
        self.sourceID = sourceID; self.sourceRevision = sourceRevision; self.text = text
        self.originalSpans = originalSpans; self.attribution = attribution
        self.protectedSpans = protectedSpans
    }
}
