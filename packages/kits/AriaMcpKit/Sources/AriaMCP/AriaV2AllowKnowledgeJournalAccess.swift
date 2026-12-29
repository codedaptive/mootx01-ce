public struct AriaV2AllowKnowledgeJournalAccess: AriaV2KnowledgeJournalAccessGate {
    public init() {}

    public func admit(
        _ operation: AriaV2KnowledgeJournalOperation,
        context: AriaV2MemoryOperationContext
    ) async -> AriaV2OperationalRefusal? {
        _ = operation
        _ = context
        return nil
    }
}
