import Foundation

public struct LoRAAdapterBoundRequest: Sendable {
    public let requestID: UUID
    public let adapterID: String
    public let renderedInput: Data
    public let maximumOutputTokens: Int
    public let deadline: Date

    public init(requestID: UUID, adapterID: String, renderedInput: Data, maximumOutputTokens: Int, deadline: Date) {
        self.requestID = requestID; self.adapterID = adapterID; self.renderedInput = renderedInput
        self.maximumOutputTokens = maximumOutputTokens; self.deadline = deadline
    }
}
