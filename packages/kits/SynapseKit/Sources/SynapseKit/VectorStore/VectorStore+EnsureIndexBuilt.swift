// VectorStore+EnsureIndexBuilt.swift
// Loading or building the resident index on first use.

import PersistenceKit

extension VectorStore {

    // MARK: - Resident index lifecycle

    /// The warm path validates generation and count inside the same committed
    /// read: the generation registry, then a COUNT of the serving binary rows.
    /// It reads those rows only when the COUNT exceeds the sidecar's live
    /// count, to leave out the ones that do not decode.
    private func _loadCurrentSidecarCandidate() async throws -> Bool {
        guard let arrayStore else { return false }
        let revision = residentRevision.value
        let candidateStore = ResidentArrayStore(sidecarURL: arrayStore.sidecarURL)
        try await candidateStore.load()
        guard residentRevision.value == revision else { return false }
        let array = await candidateStore.snapshot()
        guard residentRevision.value == revision else { return false }
        let stamp = await candidateStore.currentGenerationStamp()
        guard residentRevision.value == revision else { return false }
        let registry = try await storage.transaction(isolation: .serializable) { [residentRevision] txn -> [StorageRow]? in
            let registry = try await txn.rowStore.query(
                table: "vector_generations", where: nil, orderBy: [], limit: nil, offset: nil)
            guard residentRevision.value == revision else { return nil }
            let selection = CommittedResidentSnapshot(registry: registry, vectors: []).generations
            guard selection == stamp else { return nil }
            let countMatches = try await Self._servingBinaryCountMatches(
                liveCount: Int(array.liveCount), selection: selection, in: txn.rowStore)
            guard residentRevision.value == revision, countMatches else { return nil }
            return registry
        }
        guard residentRevision.value == revision, let registry else { return false }
        let bruteForce = BruteForceIndex()
        let mih = MIHIndex(bandCount: mihBandCount)
        await bruteForce.build(from: array)
        guard residentRevision.value == revision else { return false }
        await mih.build(from: array)
        guard residentRevision.value == revision else { return false }
        let oldWrites = await arrayStore.sidecarWriteCount
        guard residentRevision.value == revision, !publicationOwed else { return false }
        _adoptBinaryCandidate(ResidentCandidate(store: candidateStore, array: array, bruteForce: bruteForce, mih: mih),
            registry: registry, oldWrites: oldWrites)
        installedSnapshotRevision = nil
        return true
    }

    /// PK refuses a transaction only to a caller carrying the open block's
    /// scope. Publish raises `registryFlipsOpen` before entering that block,
    /// so its reentrant reads take this plain-read path. No task or publication
    /// turn is used here: the flip must not wait on a turn held by recovery
    /// waiting for the flip, nor spawn work inheriting the block's scope.
    func _serveBinaryReadDuringFlip() async throws -> Bool {
        // The transient pair needs no row addresses: subscribe only.
        _observeCommittedChanges()
        let epoch = registryFlipEpoch
        let installs = residentInstallCount
        let revision = residentRevision.value
        do {
            let registry = try await storage.rowStore.query(
                table: "vector_generations", where: nil, orderBy: [], limit: nil, offset: nil)
            let vectors = try await storage.rowStore.query(
                table: "vectors", where: .eq(Column(table: "vectors", name: "kind"), .int(0)),
                orderBy: [], limit: nil, offset: nil)
            let snapshot = CommittedResidentSnapshot(registry: registry, vectors: vectors)
            let array = ResidentArrayStore.buildArray(from: snapshot.records, kind: .binary, stride: 32)
            let bruteForce = BruteForceIndex()
            let mih = MIHIndex(bandCount: mihBandCount)
            await bruteForce.build(from: array)
            await mih.build(from: array)
            guard registryFlipsOpen > 0, registryFlipEpoch == epoch,
                  residentInstallCount == installs, residentRevision.value == revision else { return false }

            // The transient pair and its stamp become visible together. No
            // committed cache, publication result or notification is installed.
            bruteForceIndex = bruteForce
            mihIndex = mih
            liveBinaryCount = array.liveCount
            isMIHActive = liveBinaryCount >= mihThreshold
            if isMIHActive { hotIndex = mihIndex } else { hotIndex = bruteForceIndex }
            binaryPairGenerations = snapshot.generations
            indexBuilt = false
            return true
        } catch {
            throw (error as? SynapseKitError)
                ?? .storeUnavailable("in-flip binary read failed: \(error)")
        }
    }

    /// Retain a pair from a validated sidecar or committed table snapshot.
    /// During an open publish flip, build only a transient pair; leave the
    /// index unbuilt so a later access validates against committed storage.
    func _ensureIndexBuilt() async throws {
        while !indexBuilt {
            if registryFlipsOpen > 0 {
                if try await _serveBinaryReadDuringFlip() { return }
                continue
            }
            // Subscribe only: a current sidecar is accepted without the address
            // inventory. _recoverResidentState takes it when the sidecar is not
            // current, and the store's uncredited deletes take it themselves.
            _observeCommittedChanges()
            await _acquirePublicationTurn()
            defer { _releasePublicationTurn() }
            guard !indexBuilt else { return }
            do {
                if !publicationOwed, try await _loadCurrentSidecarCandidate() { return }
                try await _recoverResidentState(allowSidecar: !publicationOwed)
            } catch {
                throw _retainPublicationFailure(error)
            }
            return
        }
    }
}
