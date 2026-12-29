import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2FileFactRequest: Sendable, Equatable {
    public let subject: String
    public let predicate: String
    public let object: String
    public let sourceMemoryID: UUID?
    public let eventTime: Date?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [
            "subject", "predicate", "object", "source_memory_id", "event_time", "estate_id",
        ])
        subject = try AriaV2KnowledgeJournalRequest.subject(decoder.requireString("subject"))
        predicate = try AriaV2KnowledgeJournalRequest.nonEmpty(decoder.requireString("predicate"), path: "predicate")
        object = try AriaV2KnowledgeJournalRequest.nonEmpty(decoder.requireString("object"), path: "object")
        sourceMemoryID = try decoder.optionalUUID("source_memory_id")
        eventTime = try AriaV2KnowledgeJournalRequest.date(decoder.optionalString("event_time"), path: "event_time")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
