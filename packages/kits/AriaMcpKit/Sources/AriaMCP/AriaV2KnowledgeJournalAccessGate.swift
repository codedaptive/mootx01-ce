/// Hosts bind admission to their caller/session authorization context before
/// any lower read or write occurs. A caller-supplied estate UUID is never an
/// authorization grant.
public protocol AriaV2KnowledgeJournalAccessGate: Sendable {
    func admit(
        _ operation: AriaV2KnowledgeJournalOperation,
        context: AriaV2MemoryOperationContext
    ) async -> AriaV2OperationalRefusal?
}
