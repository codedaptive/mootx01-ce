import Foundation
import LocusKit

/// Default implementations of the backend's canonical-query and exact-selector
/// fact-search requirements, for backends that do not provide their own.
extension AriaV2KnowledgeJournalBackend {
    func canonicalFactQuery(_ query: FactQuery, context: AriaV2MemoryOperationContext,
                            requestedSourceIDs: [String]?, sourceIDExact: String?, subjectExact: String?) async throws -> FactQueryPage? {
        _ = (query, context, requestedSourceIDs, sourceIDExact, subjectExact)
        return nil
    }

    /// The selected-public grammar has no exact selectors. The authenticated
    /// provider supplies them through its fixed contract, while test doubles
    /// and public adapters retain the ordinary fact-search implementation.
    func factSearch(
        _ request: AriaV2FactSearchRequest,
        context: AriaV2MemoryOperationContext,
        sourceIDExact: String?,
        subjectExact: String?
    ) async throws -> [AriaV2KnowledgeFact] {
        _ = (sourceIDExact, subjectExact)
        return try await factSearch(request, context: context)
    }
}
