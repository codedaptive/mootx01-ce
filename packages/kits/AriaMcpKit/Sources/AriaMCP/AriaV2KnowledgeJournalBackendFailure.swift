/// A lower authority can reject an unavailable source without distinguishing a
/// missing drawer from one outside the caller's sensitivity ceiling.
public enum AriaV2KnowledgeJournalBackendFailure: Error, Sendable {
    case refusal(AriaV2OperationalRefusal)
}
