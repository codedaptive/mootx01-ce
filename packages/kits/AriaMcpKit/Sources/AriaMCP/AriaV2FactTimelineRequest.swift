import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2FactTimelineRequest: Sendable, Equatable {
    public static let defaultLimit = 200
    public static let maximumLimit = 500

    public let subject: String
    public let predicate: String?
    public let limit: Int
    public let estateID: UUID?
    public let canonicalQuery: AriaV2CanonicalFactQuery?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["subject", "predicate", "limit", "estate_id",
            "catalog_id", "shape_id", "predicates", "assertion_kinds", "polarities", "modalities",
            "source_states", "source_ids", "cursor"])
        subject = try AriaV2KnowledgeJournalRequest.nonEmpty(decoder.requireString("subject"), path: "subject")
        predicate = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("predicate"), path: "predicate")
        limit = try AriaV2KnowledgeJournalRequest.limit(
            decoder.optionalInteger("limit"), defaultValue: Self.defaultLimit, maximum: Self.maximumLimit, path: "limit")
        estateID = try decoder.optionalUUID("estate_id")
        canonicalQuery = try AriaV2CanonicalFactQuery.decode(decoder, subject: subject, predicate: predicate,
            limit: limit, estateID: estateID)
    }
}
