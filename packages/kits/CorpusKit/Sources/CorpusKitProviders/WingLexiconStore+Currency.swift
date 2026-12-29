import CorpusKit
import CryptoKit
import Foundation
import PersistenceKit
import SubstrateML
import Synchronization

extension WingLexiconStore {
    public func markDirty(wingID: String, reason: String, now: Date) async throws {
        let modelID = try Self.modelID(wingID: wingID)
        var (state, row) = try await current(modelID)
        if state.dirty && state.reason == reason { return }
        state.dirty = true
        if state.reason != "workLimit" { state.reason = reason }
        let next = state
        let covered = row?.documentCount ?? 0
        try await storage.transaction(isolation: .serializable) { transaction in
            try await self.save(next, modelID: modelID, covered: covered,
                                now: now, into: transaction.rowStore)
        }
    }

    public func isCurrent(wingID: String, membershipRevision: String) async throws -> Bool {
        let modelID = try Self.modelID(wingID: wingID)
        let (state, _) = try await current(modelID)
        return !state.dirty && state.generation != nil && state.membershipRevision == membershipRevision
    }

    public func owedWings() async throws -> [String] {
        let rows = try await storage.rowStore.query(table: "corpus_provider_counts",
            where: .isTrue, orderBy: [], limit: nil, offset: nil)
        var owed: [String] = []
        for row in rows {
            guard case let .text(model)? = row["model_id"], model.hasPrefix("ppmi-v1/"),
                  case let .text(version)? = row["model_version"], version == Self.currentVersion,
                  case let .blob(bytes)? = row["counts"] else { continue }
            let state = try Self.decodeCheckpoint(bytes)
            if state.dirty || state.generation == nil {
                owed.append(String(model.dropFirst("ppmi-v1/".count)))
            }
        }
        return owed.sorted()
    }
}
