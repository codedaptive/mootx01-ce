/// The unadvertised knowledge and journal operation vocabulary.
/// These operations are deliberately independent of `ToolDispatcher`: the
/// backend exchanges typed values with LocusKit and the service owns the v2
/// envelope projection.
public enum AriaV2KnowledgeJournalOperation: String, Sendable, Equatable {
    case connectionSearch = "moot_connection_search"
    case connectionMap = "moot_connection_map"
    case connectionProposals = "moot_connection_proposals"
    case fileFact = "moot_file_fact"
    case factSearch = "moot_fact_search"
    case retireFact = "moot_retire_fact"
    case reviewFact = "moot_review_fact"
    case factTimeline = "moot_fact_timeline"
    case writeJournal = "moot_write_journal"
    case readJournal = "moot_read_journal"
}
