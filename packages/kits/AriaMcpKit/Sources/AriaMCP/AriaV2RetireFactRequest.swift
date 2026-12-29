import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2RetireFactRequest: Sendable, Equatable {
    public let factID: UUID
    public let reason: String?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["fact_id", "reason", "estate_id"])
        factID = try decoder.requireUUID("fact_id")
        // optionalNonEmpty checks for empty string only; no length cap applies to reason.
        reason = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("reason"), path: "reason")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
