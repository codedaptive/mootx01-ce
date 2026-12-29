import AriaMCPWire
import ServingLib

/// Entry points that decode the raw JSON arguments into each operation's request.
extension AriaV2KnowledgeJournalService {
    public func connectionSearch(arguments: JSONValue) async throws -> JSONValue { try await connectionSearch(.init(arguments: arguments)) }
    public func connectionMap(arguments: JSONValue) async throws -> JSONValue { try await connectionMap(.init(arguments: arguments)) }
    public func connectionProposals(arguments: JSONValue) async throws -> JSONValue { try await connectionProposals(.init(arguments: arguments)) }
    public func fileFact(arguments: JSONValue) async throws -> JSONValue { try await fileFact(.init(arguments: arguments)) }
    public func factSearch(arguments: JSONValue) async throws -> JSONValue { try await factSearch(.init(arguments: arguments)) }

    /// Fixed-provider-only selectors that deliberately stay outside the
    /// selected-public fact-search decoder and catalog.
    public func factSearch(
        arguments: JSONValue,
        sourceIDExact: String?,
        subjectExact: String?
    ) async throws -> JSONValue {
        try await factSearch(
            .init(arguments: arguments),
            sourceIDExact: sourceIDExact,
            subjectExact: subjectExact
        )
    }
    public func retireFact(arguments: JSONValue) async throws -> JSONValue { try await retireFact(.init(arguments: arguments)) }
    public func reviewFact(arguments: JSONValue) async throws -> JSONValue { try await reviewFact(.init(arguments: arguments)) }
    public func factTimeline(arguments: JSONValue) async throws -> JSONValue { try await factTimeline(.init(arguments: arguments)) }
    public func writeJournal(arguments: JSONValue) async throws -> JSONValue { try await writeJournal(.init(arguments: arguments)) }
    public func readJournal(arguments: JSONValue) async throws -> JSONValue { try await readJournal(.init(arguments: arguments)) }
}
