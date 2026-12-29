import CorpusKit
import Foundation
import PersistenceKit
import SubstrateML
import SynapseKit

extension RoomTopicStore {
    /// Builds the room's topic basis and chest vectors into a shadow generation, then
    /// publishes it after the second source-cohort check. A refused, below-floor or
    /// cancelled build leaves the serving generation as it was.
    ///
    /// B-30 (CORPUSKIT_SPEC B-30): the first act is to find the building shadow of
    /// `nmf-v1/<room>`, if an unfinished build left one. A build that goes on to publish
    /// resumes that generation G and publishes it, rather than beginning G + 1. Every
    /// exit that does not publish abandons the shadow. An error is rethrown only after
    /// the abandon, so the caller sees the original error.
    public func build(roomID: String, membershipRevision: String, cohort: [RoomTopicDocument],
                      options: RoomTopicBuildOptions = .init(), now: Date,
                      stillCurrent: @escaping @Sendable () async throws -> Bool,
                      shouldCancel: @escaping @Sendable () async -> Bool = { false }) async throws -> RoomTopicBuildReport {
        let model = try Self.modelID(roomID: roomID)
        // The Find step of CORPUSKIT_SPEC B-30: the first act, before the floor, cohort and cancellation checks.
        let building = try await vectors.buildingShadowGenerations()[model]
        do {
            let result = try await runBuild(
                roomID: roomID, model: model, building: building,
                membershipRevision: membershipRevision, cohort: cohort, options: options,
                now: now, stillCurrent: stillCurrent, shouldCancel: shouldCancel)
            if !result.completed {
                _ = try await vectors.abandonShadowGeneration(modelIDs: [model])
            }
            return result
        } catch {
            _ = try? await vectors.abandonShadowGeneration(modelIDs: [model])
            throw error
        }
    }

    /// The room build proper. `building` is the orphan `build` found for this room, or
    /// nil. This function does not abandon: a shadow it began or resumed stays building
    /// until it publishes, and `build` ends it on every other exit.
    private func runBuild(
        roomID: String, model: String, building: Int64?, membershipRevision: String,
        cohort: [RoomTopicDocument], options: RoomTopicBuildOptions, now: Date,
        stillCurrent: @escaping @Sendable () async throws -> Bool,
        shouldCancel: @escaping @Sendable () async -> Bool
    ) async throws -> RoomTopicBuildReport {
        let oldEpoch = try await serving(model)
        let old = try await load(model, oldEpoch)?.1
        let ordered = cohort.sorted { $0.id < $1.id }
        guard options.minimumSources >= 3, options.rank > 0, options.maxIterations > 0,
              options.maxCells > 0, ordered.count >= options.minimumSources,
              ordered.count <= options.maxDocuments else { return report(cohort.count, old, "work_budget_or_floor") }
        guard Set(ordered.map(\.id)).count == ordered.count,
              ordered.allSatisfy({ $0.rawState >= 0 && $0.rawState <= 3 &&
                  ($0.rawSensitivity == 0 || $0.rawSensitivity == 16) &&
                  !$0.chestID.isEmpty && !$0.digest.isEmpty }) else { throw RoomTopicError.invalidCohort }
        let cancelledBeforeFit = await shouldCancel()
        let currentBeforeFit = try await stillCurrent()
        if Task.isCancelled || cancelledBeforeFit || !currentBeforeFit {
            return report(ordered.count, old, "changed_or_cancelled")
        }
        let counts: [[String: Int]] = ordered.map { row in
            var value: [String: Int] = [:]
            for token in defaultKeywordTokens(row.text) { value[token, default: 0] += 1 }
            return value
        }
        let vocabulary = Set(counts.flatMap { $0.keys }).sorted()
        guard !vocabulary.isEmpty, vocabulary.count <= options.maxCells / ordered.count else {
            return report(ordered.count, old, "work_budget_or_empty")
        }
        let matrix: [[Float32]] = counts.map { terms in vocabulary.map { Float32(terms[$0] ?? 0) } }
        let rank = min(options.rank, ordered.count, vocabulary.count)
        let fit = NMFAlternatingLeastSquares.factorize(V: matrix, rank: rank,
            maxIterations: options.maxIterations, seed: options.seed,
            estate: roomID, ts: now.timeIntervalSince1970)
        let cancelledAfterFit = await shouldCancel()
        let currentAfterFit = try await stillCurrent()
        guard fit.finalError.isFinite, !Task.isCancelled, !cancelledAfterFit,
              currentAfterFit else { return report(ordered.count, old, "changed_or_cancelled") }
        var grouped: [String: [Int]] = [:]
        for (i, row) in ordered.enumerated() { grouped[row.chestID, default: []].append(i) }
        let chests = grouped.keys.sorted().map { chestID -> TopicChest in
            let indexes = grouped[chestID]!
            let vector = (0..<rank).map { dimension in
                indexes.reduce(Float(0)) { $0 + fit.W[$1][dimension] } / Float(indexes.count)
            }
            return .init(id: chestID, members: indexes.map { ordered[$0].id }, vector: vector)
        }
        let payload = TopicBasis(membershipRevision: membershipRevision, vocabulary: vocabulary,
            termsByTopic: fit.H, members: ordered.map {
                .init(id: $0.id, chestID: $0.chestID, revision: $0.revision, digest: $0.digest,
                      state: $0.rawState, tier: $0.rawSensitivity)
            }, chests: chests)
        let blob = try JSONEncoder().encode(payload)
        let digest = CorpusContentDigest.digest(blob)
        // Resume the owned building shadow G when one exists; otherwise begin one.
        let shadow: Int64
        if let building {
            shadow = building
        } else {
            let allocated = try await vectors.beginShadowGeneration(modelIDs: [model])
            guard let begun = allocated[model] else { throw RoomTopicError.generationMismatch }
            shadow = begun
        }
        // The basis upsert replaces whatever row an unfinished attempt left at "<model>@G".
        // The room writes no reference or coverage rows, so nothing else at G needs clearing.
        try await basis.upsert(.init(modelID: "\(model)@\(shadow)", modelVersion: "1.1.0",
            basis: blob, trainedAt: now, trainedChunkCount: ordered.count))
        let roomVector = (0..<rank).map { k in
            fit.W.reduce(Float(0)) { $0 + $1[k] } / Float(ordered.count)
        }
        let payloads = (chests.map { ($0.id, $0.vector) } + [(roomID.lowercased(), roomVector)])
            .map { pair -> VectorPayloadInput in
                let (itemID, vector) = pair
                let raw = VectorPayload(floats: vector)
                return .init(itemID: itemID, vectorIndex: 3,
                    payload: VectorPayload(kind: .container, dim: raw.dim, bytes: raw.bytes),
                    modelID: model, modelVersion: "1.1.0", filedAt: now)
            }
        // replaceModelVectors empties G's vector rows (a resumed G's rows from the unfinished
        // attempt included) and writes the new set into the shadow.
        try await vectors.replaceModelVectors(modelID: model, payloads)
        let cancelledBeforePublish = await shouldCancel()
        let currentBeforePublish = try await stillCurrent()
        if Task.isCancelled || cancelledBeforePublish || !currentBeforePublish {
            return report(ordered.count, old, "changed_or_cancelled")
        }
        try await vectors.publishShadowGeneration(modelIDs: [model])
        return .init(requested: ordered.count, covered: ordered.count, oldGeneration: old,
            newGeneration: digest, completed: true, reason: nil, rank: rank,
            iterations: fit.iterations, reconstructionError: fit.finalError)
    }
}
