import Foundation

public struct RecomputeOutcome: Sendable, Equatable {
    public let completed: Bool
    public let finishedContainerIds: [UUID]

    public init(completed: Bool, finishedContainerIds: [UUID]) {
        self.completed = completed
        self.finishedContainerIds = finishedContainerIds
    }
}
