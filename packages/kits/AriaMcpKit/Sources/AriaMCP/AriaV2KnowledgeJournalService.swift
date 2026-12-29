/// Unadvertised typed service. Wiring it into the catalog/dispatcher remains a
/// separate admission and surface-completeness change.
public struct AriaV2KnowledgeJournalService: Sendable {
    public let backend: any AriaV2KnowledgeJournalBackend
    public let context: AriaV2MemoryOperationContext
    public let accessGate: any AriaV2KnowledgeJournalAccessGate

    public init(
        backend: any AriaV2KnowledgeJournalBackend,
        context: AriaV2MemoryOperationContext,
        accessGate: any AriaV2KnowledgeJournalAccessGate = AriaV2AllowKnowledgeJournalAccess()
    ) {
        self.backend = backend
        self.context = context
        self.accessGate = accessGate
    }
}
