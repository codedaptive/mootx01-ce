public struct AuditChronologyRepairReport: Sendable, Equatable {
    public let rowsRepaired: Int64
    public let rebuiltIndexes: [String]
}
