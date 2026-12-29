import Foundation

public struct StructuredGenerationRequest: Sendable {
    public let requestID: UUID; public let renderedInput: Data; public let maximumOutputTokens: Int; public let deadline: Date
    /// Stores the request as given; no value is checked here. `generate(request:session:)`
    /// checks `maximumOutputTokens` against the descriptor's `outputLimit`, and the rendered
    /// input length against its `inputLimit`.
    public init(requestID: UUID, renderedInput: Data, maximumOutputTokens: Int, deadline: Date) {
        self.requestID = requestID; self.renderedInput = renderedInput; self.maximumOutputTokens = maximumOutputTokens; self.deadline = deadline
    }
}
