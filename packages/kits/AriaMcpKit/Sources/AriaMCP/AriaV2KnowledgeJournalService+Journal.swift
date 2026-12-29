import AriaMCPWire
import ServingLib

/// Journal writes and reads as v2 envelopes.
extension AriaV2KnowledgeJournalService {
    public func writeJournal(_ request: AriaV2WriteJournalRequest) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.writeJournal, context: context) { return Self.refusal(.writeJournal, refusal) }
        let entry = try await backend.writeJournal(request, context: context)
        var sent: [String: JSONValue] = ["content": .string(request.content)]
        if let entryTime = request.entryTime { sent["entry_time"] = .string(Self.iso8601(entryTime)) }
        let reply = AriaV2JournalWriteConfirmation.write(arguments: .object(sent), server: Self.journal(entry))
        return Self.success(.writeJournal, effect: .write, data: reply.data, text: reply.text)
    }

    public func readJournal(_ request: AriaV2ReadJournalRequest) async throws -> JSONValue {
        if let refusal = await accessGate.admit(.readJournal, context: context) { return Self.refusal(.readJournal, refusal) }
        let entries = try await backend.readJournal(request, context: context)
        return Self.success(.readJournal, effect: .read, data: .object(["entries": .array(entries.map(Self.journal))]), text: "Read \(entries.count) authorized journal entries.")
    }
}
