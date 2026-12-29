#if GLK_MIGRATION_V1_0_TO_V1_1
// GeniusLocusKit+SharedContentVerification.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import PersistenceKitSchemaMigrations
import SynapseKit

extension GeniusLocusKit {
    func verify(
        record: SharedContentMigrationRecord,
        storage: any Storage,
        admission: SchemaUpgradeAdmission?,
        source: LocusDrawerCorpusContentSource,
        engine: CorpusContentEngine
    ) async throws {
        // No chunk-keyed artifact or copied-text table survives.
        if (try? await storage.rowStore.count(table: "chunks", where: nil)) != nil {
            throw SharedContentMigrationError.verificationFailed(
                reason: "legacy chunks table still present after retirement")
        }
        if (try? await storage.rowStore.count(table: "corpus_metadata", where: nil)) != nil {
            throw SharedContentMigrationError.verificationFailed(
                reason: "legacy corpus_metadata table still present after retirement")
        }
        let activeIDs = Set(try await source.activeContentIDs())
        // Every vector item hydrates DIRECTLY as a Drawer (or aggregates to
        // one) — no legacy chunk key survives.
        let vectorRows = try await storage.rowStore.query(
            table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil)
        let legacyChunkSet = Set(record.legacyChunkIDs)
        for row in vectorRows {
            guard case let .text(itemID)? = row["item_id"] else { continue }
            if legacyChunkSet.contains(itemID.uppercased()) {
                throw SharedContentMigrationError.verificationFailed(
                    reason: "chunk-keyed vector survived the selective delete: \(itemID)")
            }
        }
        // Reconcile checkpoints against the canonical set.
        let indexState = CorpusIndexStateStore(storage: storage)
        let indexedIDs = Set(try await indexState.allStates()
            .map(\.contentID)
            .filter { !$0.hasPrefix("\u{1F}") })
        if !activeIDs.isSubset(of: indexedIDs) {
            let missing = activeIDs.subtracting(indexedIDs).sorted().prefix(5)
            throw SharedContentMigrationError.verificationFailed(
                reason: "rebuild coverage gap — unindexed drawers: \(missing.joined(separator: ", "))")
        }
        // Per-provider coverage: every wired provider must cover every
        // active Drawer under its CURRENT basis generation, and every
        // trainable provider must actually be trained. The migration is
        // not complete while any configured lane is dark.
        for generation in await engine.providerGenerations() {
            // An EMPTY estate has nothing to train on or cover; providers
            // train at first ingest. Digest emptiness is only a failure
            // when there was a corpus to train on.
            if generation.basisDigest.isEmpty && !activeIDs.isEmpty {
                throw SharedContentMigrationError.verificationFailed(
                    reason: "provider \(generation.modelID) is untrained after basesTrained")
            }
            let covered = try await engine.coveredCount(modelID: generation.modelID) ?? 0
            if covered < activeIDs.count {
                throw SharedContentMigrationError.verificationFailed(
                    reason: "provider \(generation.modelID) covers \(covered)/\(activeIDs.count) drawers")
            }
        }
        let current = try await protectedBaseline(
            storage: storage, admission: admission, legacyVectorKeys: [])
        for (table, fold) in record.protectedBaseline {
            if table == "vectors:protected" { continue }
            if current[table] != fold {
                throw SharedContentMigrationError.verificationFailed(
                    reason: "protected table \(table) changed during migration")
            }
        }
        let baselineProtected = record.protectedBaseline["vectors:protected"]
        if let baselineProtected {
            let refold = try await protectedVectorsFold(
                storage: storage, admission: admission,
                legacyVectorKeys: Set(rebuiltVectorKeys(
                    storage: storage, excludingBaselineOf: record)))
            if refold != baselineProtected {
                throw SharedContentMigrationError.verificationFailed(
                    reason: "shared/unrelated vector bytes changed during migration")
            }
        }
    }

    /// Keys of vector rows the REBUILD created: Drawer-keyed rows under the
    /// representations the "corpus" consumer CLAIMS. Other lanes'
    /// drawer-keyed rows (a shared/unrelated representation under a
    /// different model) are NOT excluded — they must refold identically to
    /// the baseline, which is exactly the protection being proved.
    private func rebuiltVectorKeys(
        storage: any Storage, excludingBaselineOf record: SharedContentMigrationRecord
    ) async throws -> [String] {
        let indexState = CorpusIndexStateStore(storage: storage)
        let rebuilt = Set(try await indexState.allStates()
            .map(\.contentID)
            .filter { !$0.hasPrefix("\u{1F}") })
        let claims = VectorRepresentationClaims(storage: storage)
        let corpusModels = Set(
            (try await claims.claims(consumer: CorpusContentEngine.claimsConsumer))
                .map(\.modelID))
        let rows = try await storage.rowStore.query(
            table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil)
        var out: [String] = []
        for row in rows {
            guard case let .text(itemID)? = row["item_id"],
                  rebuilt.contains(itemID),
                  case let .text(modelID)? = row["model_id"],
                  corpusModels.contains(modelID),
                  case let .int(vectorIndex)? = row["vector_index"] else { continue }
            out.append("\(itemID)|\(vectorIndex)|\(modelID)")
        }
        return out
    }
}
#endif
