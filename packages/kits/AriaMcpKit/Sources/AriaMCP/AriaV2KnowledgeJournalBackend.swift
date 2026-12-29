import Foundation
import LocusKit

/// Typed lower authority for the whole family. No legacy text or JSON result
/// crosses this boundary; a production provider calls public GLK/Estate APIs.
public protocol AriaV2KnowledgeJournalBackend: Sendable {
    func connectionSearch(_ request: AriaV2ConnectionSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel]
    func connectionMap(_ request: AriaV2ConnectionMapRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel]
    func connectionProposals(_ request: AriaV2ConnectionProposalsRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeTunnel]
    func fileFact(_ request: AriaV2FileFactRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeFact
    func factSearch(_ request: AriaV2FactSearchRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact]
    /// Fixed-provider-only exact selectors. The selected v2 request remains
    /// selector-free; this requirement lets the concrete first-party backend
    /// receive the private contract values through an existential service.
    func factSearch(_ request: AriaV2FactSearchRequest, context: AriaV2MemoryOperationContext, sourceIDExact: String?, subjectExact: String?) async throws -> [AriaV2KnowledgeFact]
    func canonicalFactQuery(_ query: FactQuery, context: AriaV2MemoryOperationContext,
                           requestedSourceIDs: [String]?, sourceIDExact: String?, subjectExact: String?) async throws -> FactQueryPage?
    func retireFact(_ request: AriaV2RetireFactRequest, context: AriaV2MemoryOperationContext) async throws
    func reviewFact(_ request: AriaV2ReviewFactRequest, context: AriaV2MemoryOperationContext) async throws
    func factTimeline(_ request: AriaV2FactTimelineRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeFact]
    func writeJournal(_ request: AriaV2WriteJournalRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeJournalEntry
    func readJournal(_ request: AriaV2ReadJournalRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeJournalEntry]
}
