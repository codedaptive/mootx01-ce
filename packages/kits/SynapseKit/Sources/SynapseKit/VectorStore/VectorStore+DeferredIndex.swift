// VectorStore+DeferredIndex.swift
// Deferred-index bulk-write windows.

extension VectorStore {

    // MARK: - Deferred-index bulk writes

    /// Enter deferred-index mode for a burst of `addPayloads` writes.
    ///
    /// While active, each `addPayloads` appends to the durable table and the
    /// resident array but defers the MIH + brute-force index rebuild;
    /// `publishResidentIndex()` rebuilds once at the end. The corpus ingest drain
    /// wraps a drain burst in begin/publish so a bulk import pays ONE index
    /// rebuild instead of one per write (O(N) vs O(N²)). Idempotent: re-entering
    /// an already-active window keeps the existing seeded live-key set.
    ///
    /// Works with OR without a sidecar: with a sidecar, deferred writes go to the
    /// resident array store; without one (the resident array is then
    /// memory-only), they accumulate in `deferredPendingRecords` and the
    /// single rebuild at publish merges them in one pass.
    public func beginDeferredIndex() async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        guard !deferredIndexActive else { return }
        try await _ensureIndexBuilt()
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        guard !deferredIndexActive else { return }
        // Seed live keys from the currently-published snapshot so replacement
        // detection across the window is O(batch), not O(N), per call. The map
        // outlives the window: a publish keeps it current and only a write
        // outside a window (the immediate path, a rebuild from the table)
        // drops it, so a run of windows (the span-encode duty, one window per
        // batch) seeds it once rather than scanning the array per window.
        _ = try await liveKeyMap()
        deferredPendingRecords = []
        deferredReplacedKeys = []
        deferredIndexDirty = false
        deferredIndexActive = true
    }

    /// The live keys of the resident array by logical position, seeded from
    /// the array on first use and maintained by every write that goes
    /// through the store; dropped by a rebuild from the table.
    func liveKeyMap() async throws -> [VKLogicalPos: Set<VectorRecordKey>] {
        if let deferredLiveKeys { return deferredLiveKeys }
        let snap = await bruteForceIndex.currentSnapshot()
        var keys: [VKLogicalPos: Set<VectorRecordKey>] = [:]
        keys.reserveCapacity(Int(snap.count))
        for i in 0..<Int(snap.count) where !snap.isTombstoned(i) {
            let key = snap.keys[i]
            keys[VKLogicalPos(itemID: key.itemID, vectorIndex: key.vectorIndex, modelID: key.modelID), default: []].insert(key)
        }
        deferredLiveKeys = keys
        return keys
    }

    /// The resident binary array the brute-force index scans, for tests that
    /// pin the array and its partition table against a full rebuild.
    func snapshotForTesting() async -> ResidentVectorArray {
        await bruteForceIndex.currentSnapshot()
    }

    /// Rebuild the resident MIH + brute-force index once from the final resident
    /// array snapshot, ending deferred-index mode.
    ///
    /// Every publish leaves the commit observer started. An idle window rebuilds
    /// nothing only when no publication is owed and no queued notification needs
    /// installing. A failed publication or caller-transaction
    /// staging requires a full rebuild under its own storage transaction. Success
    /// means that snapshot is installed on this handle, not that later commits
    /// are acknowledged; those follow through their ordered notifications. Failure
    /// retains the obligation and throws a typed error. Publishing inside the
    /// caller's own open transaction is a caller error, neither detected nor
    /// deferred; backend-specific outcomes are documented in
    /// SYNAPSEKIT_INTERFACE.md. Outside that case, recovery reads committed rows.
    public func publishResidentIndex() async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        try await _observeCommittedChangesWithAddresses()
        deferredIndexActive = false
        _discardLocallyMirroredChanges()
        do {
            if publicationOwed || !committedChanges.isEmpty {
                try await _recoverResidentState()
                return
            }
            guard deferredIndexDirty else { return }
            _markPublicationOwed()
            let revision = residentRevision.value
            try await _publishDeferredWindow()
            if residentRevision.value != revision {
                try await _recoverResidentState()
            }
            publicationOwed = false
            publicationError = nil
            _completeLocalNotifications()
        } catch {
            throw _retainPublicationFailure(error)
        }
    }
}
