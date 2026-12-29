import Foundation

public struct RuntimeReservation: Sendable, Hashable {
    public let leaseID: UUID; public let ownerID: String; public let packageID: String
    public let priority: RuntimePriority; public let reservedBytes: Int64; public let deadline: Date
}
