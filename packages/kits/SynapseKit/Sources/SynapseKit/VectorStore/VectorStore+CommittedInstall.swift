// VectorStore+CommittedInstall.swift
// Installing committed changes into resident state.

extension VectorStore {

    /// A finite worker, not a stream loop retaining the store. Serving changes
    /// rebuild from a committed snapshot; shadow-only deliveries leave the serving
    /// lanes alone. Failure retains the queue and obligation for a later publish.
    /// While a deferred-index window is open it installs nothing and leaves the
    /// queue and obligation for the window's publish. That check runs under the
    /// publication turn, because the window opens under the turn and a waiting
    /// worker is handed the turn directly.
    func _installCommittedChanges() async {
        if let commitWorkerEntryHold { await commitWorkerEntryHold() }
        do {
            try shadowAdmission?.enterOrdinary()
            commitWorkerAdmissionProbe?(true)
        } catch {
            commitWorkerAdmissionProbe?(false)
            commitWorker = nil
            return
        }
        defer { shadowAdmission?.leaveOrdinary() }
        await _acquirePublicationTurn()
        var installed = false
        defer {
            _releasePublicationTurn()
            commitWorker = nil
            if installed { _scheduleCommitWorker() }
        }
        guard !deferredIndexActive else { return }
        do {
            if committedChanges.isEmpty {
                try await _installNotifiedFloatRows()
            } else {
                try await _recoverResidentState()
            }
            installed = true
        } catch {
            _ = _retainPublicationFailure(error)
        }
    }

    /// Apply the committed serving row at every pended float position. Runs
    /// under the publication turn, so no receipt pends a position while it
    /// reads.
    private func _installNotifiedFloatRows() async throws {
        let pended = notifiedFloatPositions
        try await _applyServingFloatRows(try await _readCommittedServingRows(at: pended))
        notifiedFloatPositions.removeFirst(pended.count)
    }

    /// Before a float query reads a resident lane, install every pended
    /// notified float row, so the query never serves a lane missing a
    /// committed row (SPEC B-13h: a stale graph is never served; B-3f). Runs
    /// inside a deferred-index window too: the float apply touches no binary
    /// window state. If the install fails, the pended models' float lanes are
    /// dropped instead, so the query reads the table.
    func _installNotifiedFloatRowsBeforeQuery() async {
        guard !notifiedFloatPositions.isEmpty else { return }
        await _acquirePublicationTurn()
        defer { _releasePublicationTurn() }
        guard !notifiedFloatPositions.isEmpty else { return }
        do {
            try await _installNotifiedFloatRows()
        } catch {
            for model in Set(notifiedFloatPositions.map(\.modelID)) {
                floatIndices.removeValue(forKey: model)
                _invalidateHNSWLane(for: model)
            }
            notifiedFloatPositions.removeAll()
        }
    }
}
