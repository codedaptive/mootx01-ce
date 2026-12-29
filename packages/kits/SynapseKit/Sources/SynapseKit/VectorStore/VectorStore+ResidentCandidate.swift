// VectorStore+ResidentCandidate.swift
// The resident binary candidate and its adoption. Building one
// (`_buildResidentCandidate`) is in VectorStore.swift: it writes
// `sidecarRebuildCount`, whose `private(set)` setter only that file can reach.

import PersistenceKit

extension VectorStore {

    struct ResidentCandidate: Sendable {
        let store: ResidentArrayStore?
        let array: ResidentVectorArray
        let bruteForce: BruteForceIndex
        let mih: MIHIndex
    }

    /// Both the warm load and recovery install a fully built private pair in
    /// one actor turn; neither mutates the serving pair across suspensions.
    func _adoptBinaryCandidate(_ candidate: ResidentCandidate, registry: [StorageRow], oldWrites: Int) {
        retiredSidecarWriteCount += oldWrites
        arrayStore = candidate.store
        bruteForceIndex = candidate.bruteForce
        mihIndex = candidate.mih
        liveBinaryCount = candidate.array.liveCount
        isMIHActive = liveBinaryCount >= mihThreshold
        if isMIHActive { hotIndex = mihIndex } else { hotIndex = bruteForceIndex }
        binaryPairGenerations = CommittedResidentSnapshot(registry: registry, vectors: []).generations
        residentInstallCount &+= 1
        _installGenerationSelection(registry)
        indexBuilt = true
    }

    func _installGenerationSelection(_ registry: [StorageRow]) {
        servingGenerations = [:]
        shadowGenerations = [:]
        shadowStates = [:]
        for row in registry {
            guard case let .text(model)? = row["model_id"],
                  case let .int(serving)? = row["serving_generation"] else { continue }
            servingGenerations[model] = serving
            if case let .text(state)? = row["shadow_state"] {
                shadowStates[model] = state
                if state == "building", case let .int(shadow)? = row["shadow_generation"] {
                    shadowGenerations[model] = shadow
                }
            }
        }
    }
}
