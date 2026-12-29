import Foundation

public struct ClassificationRequest: Sendable {
    public let requestID: UUID; public let text: String; public let labels: [RuntimeLabel]
    public let multiLabel: Bool; public let taskRecipe: String; public let limit: Int; public let deadline: Date
    /// Stores the request as given; no value is checked here. `classify(request:session:)`
    /// checks `limit`, the label list, `text` against the descriptor's `inputLimit`, and
    /// `deadline` before the backend runs.
    public init(requestID: UUID, text: String, labels: [RuntimeLabel], multiLabel: Bool,
                taskRecipe: String, limit: Int, deadline: Date) {
        self.requestID = requestID; self.text = text; self.labels = labels; self.multiLabel = multiLabel
        self.taskRecipe = taskRecipe; self.limit = limit; self.deadline = deadline
    }
}
