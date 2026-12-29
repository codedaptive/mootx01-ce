import AriaMCPWire
import Foundation
import ServingLib

/// `moot_review_fact` (contract 2.0.0 C17): the user's accept or decline of
/// one provisional extracted fact. Accept clears its provisional state;
/// decline retires it through the retire path with the decline recorded.
public struct AriaV2ReviewFactRequest: Sendable, Equatable {
    public enum Decision: String, Sendable, Equatable { case accept, decline }
    public let factID: UUID
    public let decision: Decision
    /// Recorded in a decline's audit reason (`declined: <note>`).
    public let note: String?
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["fact_id", "decision", "note", "estate_id"])
        factID = try decoder.requireUUID("fact_id")
        guard let decision = try decoder.optionalString("decision").flatMap(Decision.init(rawValue:)) else {
            throw AriaV2InvalidArgument(path: "decision", message: "Expected 'accept' or 'decline'.").jsonRPCError
        }
        self.decision = decision
        note = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("note"), path: "note")
        estateID = try decoder.optionalUUID("estate_id")
    }
}
