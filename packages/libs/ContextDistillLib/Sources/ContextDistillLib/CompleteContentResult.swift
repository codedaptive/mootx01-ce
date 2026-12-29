// The result of the complete-form-visible-v6 reducer.

import Foundation

/// Complete representation, not a semantic quality qualification. Original text remains authoritative.
public struct CompleteContentResult: Sendable {
    public let version: String
    public let text: String
    public let sourceSHA256: String
    public let representationSHA256: String
    public let visibleRefs: Bool
    public let originalTokens: Int
    public let outputTokens: Int
    public let referenceExpansionError: ReferenceExpansionError?
    public let qualityQualified = false
    public let modelAssistance = false
}
