import Foundation

// MARK: - ReviewConfiguration

/// The knobs the builders read. One value type so a caller configures a Review
/// Center once and every builder agrees.
public struct ReviewConfiguration: Sendable, Equatable {
    /// The wing whose tunnel graph the keystones lens ranks. `moot_lens_keystones`
    /// REQUIRES a wing (it has no estate-wide mode), so this has to be supplied.
    /// Default matches the substrate's own default wing for agent-filed memories.
    public let wing: String
    /// How many keystones to request (`topK`).
    public let keystoneCount: Int
    /// Row cap for context `moot_memory_search` and end-of-day `moot_fact_search`.
    /// The fact-search cap applies after the server windows facts to today.
    /// Weekly conflict resolution uses a separate per-group bound.
    public let searchLimit: Int
    /// How many journal entries to read (`limit`), before client-side filtering.
    public let journalEntryCount: Int
    /// Query text for the "recent context" recall. A query is required by
    /// `moot_memory_search`; this estate-neutral default is also used by the
    /// summarize worker.
    public let contextQuery: String
    /// Keep journal entries from this agent_name after reading them. `nil` keeps
    /// every returned agent; the producer does not accept an agent filter.
    public let journalAgent: String?

    public init(
        wing: String = "Agentic Memory",
        keystoneCount: Int = 5,
        searchLimit: Int = 20,
        journalEntryCount: Int = 10,
        contextQuery: String = "recent work",
        journalAgent: String? = nil
    ) {
        self.wing = wing
        self.keystoneCount = keystoneCount
        self.searchLimit = searchLimit
        self.journalEntryCount = journalEntryCount
        self.contextQuery = contextQuery
        self.journalAgent = journalAgent
    }
}
