import AriaMCPWire
import Foundation
import LocusKit
import ServingLib

public struct AriaV2FactSearchRequest: Sendable, Equatable {
    public static let defaultLimit = 100
    public static let maximumLimit = 500

    public let query: String?
    public let subject: String?
    public let predicate: String?
    public let object: String?
    public let limit: Int
    public let estateID: UUID?
    public let canonicalQuery: AriaV2CanonicalFactQuery?
    /// `filter` (contract 2.0.0 C17): `provisional` or `accepted` facts only,
    /// the fact form of memory search's `unconfirmed` / `userConfirmed`.
    /// Nil returns both.
    public let reviewState: KGFactReviewState?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [
            "query", "subject", "predicate", "object", "limit", "estate_id", "filter",
            "catalog_id", "shape_id", "predicates", "assertion_kinds", "polarities",
            "modalities", "source_states", "source_ids", "cursor",
        ])
        query = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("query"), path: "query")
        subject = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("subject"), path: "subject")
        predicate = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("predicate"), path: "predicate")
        object = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("object"), path: "object")
        limit = try AriaV2KnowledgeJournalRequest.limit(
            decoder.optionalInteger("limit"), defaultValue: Self.defaultLimit, maximum: Self.maximumLimit, path: "limit")
        estateID = try decoder.optionalUUID("estate_id")
        canonicalQuery = try AriaV2CanonicalFactQuery.decode(decoder, subject: subject, predicate: predicate,
            limit: limit, estateID: estateID, textQuery: query, object: object)
        if let filter = try decoder.optionalString("filter") {
            guard let state = KGFactReviewState(rawValue: filter) else {
                throw AriaV2InvalidArgument(path: "filter", message: "Expected 'provisional' or 'accepted'.").jsonRPCError
            }
            reviewState = state
        } else { reviewState = nil }
    }
}
