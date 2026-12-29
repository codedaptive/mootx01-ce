import CorpusKit
import CryptoKit
import Foundation
import PersistenceKit
import SubstrateML
import Synchronization

extension WingLexiconStore {
    /// Full admitted cohort replaces the current generation in one transaction.
    /// Cancellation or a changed membership leaves the old dirty checkpoint.
    public func rebuild(wingID: String, membershipRevision: String,
                        cohort: [WingLexiconDocument], now: Date,
                        maxDocuments: Int = 4_096,
                        stillCurrent: @escaping @Sendable () async throws -> Bool
    ) async throws -> WingLexiconBuildReport {
        let modelID = try Self.modelID(wingID: wingID)
        let (prior, _) = try await current(modelID)
        guard !membershipRevision.isEmpty, maxDocuments >= 3,
              (3...maxDocuments).contains(cohort.count),
              cohort.allSatisfy(Self.admitted),
              Set(cohort.map(\.id)).count == cohort.count else {
            throw WingLexiconError.invalidCohort
        }
        guard try await stillCurrent() else { throw WingLexiconError.changedCohort }
        let references = try await counts.references(modelID: modelID, modelVersion: Self.currentVersion)
        let identities = Dictionary(uniqueKeysWithValues: cohort.map { ($0.id, $0) })
        let folded = !["revisedSource", "workLimit"].contains(prior.reason ?? "") && references.count == cohort.count && references.allSatisfy { ref in
            identities[ref.contentID].map { $0.revision == ref.revision && $0.digest == ref.digest } ?? false
        }
        var pairs: [String: [String: UInt64]] = folded ? prior.pairs : [:]
        if !folded { try Self.addPairs(from: cohort, into: &pairs) }
        let directed = pairs.keys.sorted().flatMap { source in
            pairs[source]!.keys.sorted().map { context in
                DirectedPairCount(sourceTermID: source, contextTermID: context,
                                  count: pairs[source]![context]!)
            }
        }
        let ppmi = try PPMI.neighbours(request: .init(counts: directed,
            keep: 32, workLimit: 2_000_000))
        guard ppmi.completed else { throw WingLexiconError.workLimit }
        let generation = Self.generation(wingID: wingID,
            membershipRevision: membershipRevision, cohort: cohort)
        let payloads = try ppmi.neighbours.keys.sorted().map { term in
            (term, try Self.encode(ppmi.neighbours[term]!))
        }
        guard try await stillCurrent() else { throw WingLexiconError.changedCohort }
        let next = Checkpoint(generation: generation,
            membershipRevision: membershipRevision, dirty: false, reason: nil, pairs: pairs)
        try await openPayloadDeclaration()
        try await storage.transaction(isolation: .serializable) { transaction in
            guard try await stillCurrent() else { throw WingLexiconError.changedCohort }
            _ = try await transaction.rowStore.delete(table: "corpus_wing_lexicon_payload",
                where: .eq(Column(table: "corpus_wing_lexicon_payload", name: "model_id"), .text(modelID)))
            for (term, payload) in payloads {
                _ = try await transaction.rowStore.upsert(table: "corpus_wing_lexicon_payload",
                    values: ["model_id": .text(modelID), "generation": .text(generation),
                             "term": .text(term), "payload": .blob(payload)],
                    conflictColumns: ["model_id", "generation", "term"])
            }
            _ = try await transaction.rowStore.delete(table: "corpus_provider_count_references",
                where: .and([
                    .eq(Column(table: "corpus_provider_count_references", name: "model_id"), .text(modelID)),
                    .eq(Column(table: "corpus_provider_count_references", name: "model_version"), .text(Self.currentVersion))
                ]))
            for document in cohort.sorted(by: { $0.id < $1.id }) {
                try await self.counts.upsertReference(PersistedCountsReference(
                    modelID: modelID, modelVersion: Self.currentVersion, contentID: document.id,
                    revision: document.revision, digest: document.digest, updatedAt: now),
                    into: transaction.rowStore)
            }
            try await self.save(next, modelID: modelID, covered: cohort.count,
                                now: now, into: transaction.rowStore)
        }
        return WingLexiconBuildReport(wingID: wingID, oldGeneration: prior.generation,
            newGeneration: generation, covered: cohort.count, completed: true, reason: nil)
    }

    private static func generation(wingID: String, membershipRevision: String,
                                   cohort: [WingLexiconDocument]) -> String {
        let records = cohort.sorted { $0.id < $1.id }.map {
            "\($0.id)\u{0}\($0.revision)\u{0}\($0.digest)"
        }.joined(separator: "\n")
        let bytes = Data("ppmi-v1\n\(wingID.lowercased())\n\(membershipRevision)\n\(records)".utf8)
        return SHA256.hash(data: bytes).map { String(format: "%02x", $0) }.joined()
    }

    private static func encode(_ neighbours: [PPMINeighbour]) throws -> Data {
        var data = Data([0x57, 0x4c, 0x58, 0x31, UInt8(neighbours.count)])
        for neighbour in neighbours {
            let term = Data(neighbour.termID.utf8)
            guard term.count <= UInt16.max else { throw WingLexiconError.corruptPayload }
            data.append(UInt8(term.count >> 8)); data.append(UInt8(term.count & 0xff))
            data.append(term)
            let score = UInt16(bitPattern: try PPMI.encode(score: neighbour.score))
            data.append(UInt8(score >> 8)); data.append(UInt8(score & 0xff))
        }
        return data
    }
}
