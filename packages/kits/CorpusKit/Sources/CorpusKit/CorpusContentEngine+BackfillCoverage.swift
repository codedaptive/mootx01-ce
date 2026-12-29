import Foundation
import PersistenceKit
import SynapseKit

extension CorpusContentEngine {
    @discardableResult
    public func backfillProviderCoverage(
        now: Date, batchSize: Int = 500, parallelism: Int? = nil
    ) async throws -> Int {
        let targets: [(index: Int, modelID: String, digest: String)] =
            slots.enumerated().compactMap { index, slot in
                guard slot.basisDigest != Self.untrainedDigest else { return nil }
                return (index, slot.provider.modelID, slot.basisDigest)
            }
        guard !targets.isEmpty else { return 0 }
        guard case .wholeContent = configuration.indexUnit else {
            throw CorpusKitError.invalidConfiguration(
                "backfillTrainableCoverage supports the wholeContent index unit "
                + "(the mandatory attached policy); passage engines reindex instead")
        }
        let claimSet = try await registerDesiredClaims(now: now)

        // Missing set per slot from the durable coverage rows (the resume
        // authority — a stale-digest row is missing by definition).
        var missingBySlot: [Int: Set<CorpusContentID>] = [:]
        let indexed = Set(try await indexedContentIDs())
        for target in targets {
            let covered = try await coverageStore.coveredContentIDs(
                modelID: target.modelID, basisDigest: target.digest)
            missingBySlot[target.index] = indexed.subtracting(covered)
        }
        let affected = missingBySlot.values.reduce(into: Set<CorpusContentID>()) {
            $0.formUnion($1)
        }
        var written = 0
        var batchIndex = 0
        let cap = max(1, parallelism ?? ProcessInfo.processInfo.activeProcessorCount)
        let computeTargets = targets.map { target in
            StructuralProvider(
                provider: slots[target.index].provider,
                modelID: target.modelID,
                modelVersion: slots[target.index].provider.modelVersion,
                basisDigest: target.digest,
                writeBinary: target.index == 0 || configuration.mode == .standalone,
                writeFloat: claimSet.contains(VectorRepresentationKey(
                    modelID: target.modelID,
                    modelVersion: slots[target.index].provider.modelVersion,
                    vectorIndex: 1)))
        }
        let targetSlotIndices = targets.map(\.index)
        let missingSnapshot = missingBySlot
        for chunk in affected.sorted().chunked(into: batchSize) {
            var records: [CorpusContentRecord] = []
            records.reserveCapacity(chunk.count)
            for id in chunk {
                if let record = try await source.record(for: id) { records.append(record) }
            }
            let prepared = try await boundedConcurrentMap(records, cap: cap) { record in
                var rows: [VectorPayloadInput] = []
                var covered: [(CorpusContentID, String, String)] = []
                // Backfill uses the same dense-composition text as initial
                // indexing — recomposability rule: same input, same vector.
                let denseText = record.effectiveDenseText
                for (targetIndex, target) in computeTargets.enumerated()
                    where missingSnapshot[targetSlotIndices[targetIndex]]?.contains(record.id) == true
                {
                    let (engram, floats) = try await target.provider.embedPair(denseText)
                    if target.writeBinary {
                        rows.append(VectorPayloadInput(
                            itemID: record.id, vectorIndex: 0,
                            payload: VectorPayload(engram: engram),
                            modelID: target.modelID, modelVersion: target.modelVersion,
                            filedAt: record.filedAt))
                    }
                    if target.writeFloat, !floats.isEmpty {
                        rows.append(VectorPayloadInput(
                            itemID: record.id, vectorIndex: 1,
                            payload: try RIRepresentation.storagePayload(floats: floats, modelID: target.modelID),
                            modelID: target.modelID, modelVersion: target.modelVersion,
                            filedAt: record.filedAt))
                    }
                    covered.append((record.id, target.modelID, target.basisDigest))
                }
                return (rows, covered)
            }
            let rows = prepared.flatMap(\.0)
            let covered = prepared.flatMap(\.1)
            if !rows.isEmpty {
                try await vectorStore.addPayloads(rows)
            }
            try _backfillFaultHook?(.afterVectors, batchIndex)
            try await coverageStore.markCovered(covered, now: now)
            // Stamp the bitmap coverage bits for every content row covered in
            // this backfill batch. Coverage store write is already durable above.
            try await stampCoverageBitmaps(covered: covered)
            try _backfillFaultHook?(.afterCoverage, batchIndex)
            written += covered.count
            batchIndex += 1
        }
        return written
    }
}
