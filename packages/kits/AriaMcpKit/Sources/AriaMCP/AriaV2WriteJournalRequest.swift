import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2WriteJournalRequest: Sendable, Equatable {
    public let content: String
    public let entryTime: Date?
    public let tags: String?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["content", "entry_time", "tags", "estate_id"])
        content = try AriaV2KnowledgeJournalRequest.nonEmpty(decoder.requireString("content"), path: "content")
        entryTime = try AriaV2KnowledgeJournalRequest.date(decoder.optionalString("entry_time"), path: "entry_time")
        tags = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("tags"), path: "tags")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
