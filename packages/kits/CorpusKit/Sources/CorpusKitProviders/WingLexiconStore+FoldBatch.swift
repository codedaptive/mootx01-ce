import CorpusKit
import CryptoKit
import Foundation
import PersistenceKit
import SubstrateML
import Synchronization

extension WingLexiconStore {
    /// New revisions fold at one bounded batch boundary. A rewritten source
    /// cannot be subtracted without its old pair inventory, so it immediately
    /// invalidates the current generation and waits for a full cohort rebuild.
    public func foldBatch(wingID: String, membershipRevision: String,
                          documents: [WingLexiconDocument], now: Date,
                          maxDocuments: Int = 32) async throws -> WingLexiconBuildReport {
        let modelID = try Self.modelID(wingID: wingID)
        guard !membershipRevision.isEmpty, maxDocuments > 0,
              documents.count <= maxDocuments,
              documents.allSatisfy(Self.admitted),
              Set(documents.map(\.id)).count == documents.count else {
            throw WingLexiconError.invalidCohort
        }
        var (state, row) = try await current(modelID)
        let old = state.generation
        let prior = try await counts.referencesFor(modelID: modelID,
            modelVersion: Self.currentVersion, contentIDs: documents.map(\.id))
        var novel: [WingLexiconDocument] = []
        var reason: String? = ["revisedSource", "workLimit"].contains(state.reason ?? "") ? state.reason : nil
        for document in documents {
            if let existing = prior[document.id] {
                if existing.revision == document.revision && existing.digest == document.digest { continue }
                reason = "revisedSource"
                break
            }
            novel.append(document)
        }
        if state.reason == "workLimit" { reason = state.reason }
        if reason == nil && !state.membershipRevision.isEmpty &&
            state.membershipRevision != membershipRevision { reason = "changedCohort" }
        if reason == nil { try Self.addPairs(from: novel, into: &state.pairs) }
        if !novel.isEmpty || reason != nil {
            state.dirty = true
            state.reason = reason ?? "newSources"
            state.membershipRevision = membershipRevision
            let next = state
            let folded = reason == nil ? novel : []
            let covered = (row?.documentCount ?? 0) + folded.count
            try await storage.transaction(isolation: .serializable) { transaction in
                try await self.save(next, modelID: modelID,
                    covered: covered, now: now,
                    into: transaction.rowStore)
                for document in folded {
                    try await self.counts.upsertReference(PersistedCountsReference(
                        modelID: modelID, modelVersion: Self.currentVersion,
                        contentID: document.id, revision: document.revision,
                        digest: document.digest, updatedAt: now), into: transaction.rowStore)
                }
            }
        }
        let foldedCount = reason == nil ? novel.count : 0
        return WingLexiconBuildReport(wingID: wingID, oldGeneration: old,
            newGeneration: nil, covered: (row?.documentCount ?? 0) + foldedCount,
            completed: novel.isEmpty && reason == nil && !state.dirty,
            reason: state.reason)
    }
}
