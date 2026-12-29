import Foundation

public struct RuntimeReserveRequest: Sendable {
    public let ownerID: String; public let packageID: String; public let priority: RuntimePriority
    public let requestBytes: Int64; public let deadline: Date
    /// Stores the reservation request as given; no value is checked here.
    /// `reserve(request:)` is where the request is evaluated against the budget.
    public init(ownerID: String, packageID: String, priority: RuntimePriority, requestBytes: Int64, deadline: Date) {
        self.ownerID = ownerID; self.packageID = packageID; self.priority = priority
        self.requestBytes = requestBytes; self.deadline = deadline
    }
}
