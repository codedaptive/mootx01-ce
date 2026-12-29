import Foundation
import GeniusLocusKit
import LocusKit

/// Journal writes and reads.
extension AriaV2GeniusLocusKnowledgeJournalBackend {
    public func writeJournal(_ request: AriaV2WriteJournalRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2KnowledgeJournalEntry {
        try validateEstate(request.estateID, context: context)
        let instant = context.now()
        let entry = DiaryEntry(
            agentName: "mcp-agent",
            entry: request.content,
            topic: request.tags ?? "mcp-session",
            wing: "agents",
            room: "diary",
            filedAt: request.entryTime ?? instant,
            embeddingModelID: "default",
            operationalBitmap: Int64(DiaryActorClass.mcpAgent.rawValue) << 7)
        // now is the request instant, not the entry's filedAt: a caller-supplied entryTime must not backdate the estate.
        try await kit.addDiaryEntry(in: handle, entry, now: instant)
        return .init(agentName: entry.agentName, entry: entry.entry, writtenAt: entry.filedAt)
    }

    public func readJournal(_ request: AriaV2ReadJournalRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2KnowledgeJournalEntry] {
        try validateEstate(request.estateID, context: context)
        return try await kit.readDiaryEntries(in: handle, agentName: "mcp-agent", lastN: request.limit, now: context.now())
            .filter { entry in
                (request.before == nil || entry.filedAt < request.before!) &&
                (request.after == nil || entry.filedAt > request.after!)
            }
            .map { .init(agentName: $0.agentName, entry: $0.entry, writtenAt: $0.filedAt) }
    }
}
