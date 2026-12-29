// GeniusLocusKit+rebuildDerivedAccelerators.swift
//
// Rebuilds an open estate's derived accelerators and installs its matrix tier;
// the hydrate sequence is described in GeniusLocusKit+openInMemory.swift.

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitReplication
import SubstrateTypes

public extension GeniusLocusKit {

    /// Rebuild an already-open estate's derived accelerators and install its
    /// matrix tier, using the caller-supplied clock for decayed C and T.
    ///
    /// The hydrated `open(inMemory:owner:hydrateFrom:now:)` calls this itself;
    /// hosts also call it after a plain open. With registered storage, an isolated
    /// worker bridges the durable audit into a transient `UnifiedAuditLog`, loads
    /// the active matrix generation or fully rebuilds, and folds count matrices
    /// forward. It stages bounded row batches and atomically publishes a complete
    /// generation unless frozen. If it joins a pass with a different decay clock,
    /// this convenience waits and retries through the same worker until the result
    /// matches `now` in epoch milliseconds. Standing signals enqueue only.
    ///
    /// A bare estate without registered storage rebuilds in place from its
    /// drawers and their bridged audit trails. It installs a deterministic tier
    /// for the supplied `now` without publishing a storage generation. Neither
    /// branch retains the transient audit log at the GLK level.
    ///
    /// Each successful non-frozen storage-backed refresh publishes a new
    /// generation. Equal tiers across repeated calls require the same audit
    /// events, drawer event times, and `now`. Both branches flush the vector
    /// sidecar only when neither the argument nor the handle is frozen.
    ///
    /// - Parameters:
    ///   - handle: A registered, open estate that is not quiesced or draining.
    ///   - now: Generation timestamp and clock for time-dependent decay.
    ///   - frozen: When true, or when the handle is in `matrixFrozenHandles`,
    ///     suppress generation publication and vector-sidecar flush while still
    ///     rebuilding and installing the in-memory tier.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale or closed handle,
    ///   or a closed or replaced worker during refresh;
    ///   `GeniusLocusKitError.estateQuiesced` for a quiesced or draining estate
    ///   at entry or after a successful refresh wait; `VerbError` for any other
    ///   refresh failure; and, for a bare estate, the drawer or audit read's own
    ///   error. After suspension, stale-handle refusal takes precedence over a
    ///   worker error, which takes precedence over `estateQuiesced`. Refusal does
    ///   not undo a generation already published and installed.
    ///   Vector-sidecar flush failures are logged rather than thrown.
    func rebuildDerivedAccelerators(
        for handle: EstateHandle,
        now: Date,
        frozen: Bool = false
    ) async throws {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        guard registry[handle] != nil else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        if mountStates[handle] == .quiesced || mountStates[handle] == .draining {
            throw GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)
        }

        if storages[handle] == nil {
            // Bare estates still own drawers and audit trails, but have no
            // persistence owner from which a matrix worker can load a generation.
            let estate = try estate(for: handle)
            let drawers = try await estate.allDrawers()
            var audit = UnifiedAuditLog()
            var eventTimes: [UUID: Int64] = [:]
            for drawer in drawers {
                let events = try await estate.auditTrail(rowID: drawer.id)
                for event in events { audit.add(contentsOf: AuditBridge.bridge(event)) }
                if let id = UUID(uuidString: drawer.id) {
                    eventTimes[id] = EpochMillis.from(drawer.eventTime)
                }
            }
            let nowMs = EpochMillis.from(now)
            var tier = MatrixTier.fullRebuild(from: audit, eventTimes: eventTimes)
            tier.coOccurrenceDecayed = MatrixTier.decayedCoOccurrence(from: audit, nowMs: nowMs)
            tier.temporalCausalityDecayed = MatrixTier.rebuildTemporal(
                from: audit, startWatermark: .zero, eventTimes: eventTimes, decayNowMs: nowMs
            ).temporalCausalityDecayed
            tier.decayedAsOfMs = nowMs
            guard registry[handle] != nil else {
                throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
            }
            if mountStates[handle] == .quiesced || mountStates[handle] == .draining {
                throw GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)
            }
            registerMatrixTier(tier, for: handle)
        } else {
            let worker = try matrixWorker(for: handle)
            let nowMs = EpochMillis.from(now)
            while true {
                do {
                    // `requestMatrixRefresh` resolves this same worker before its
                    // first suspension, so request and wait share one retirement check.
                    _ = try await requestMatrixRefresh(forVerb: "rebuildDerivedAccelerators", handle, now: now, frozen: frozen)
                } catch {
                    // Close removes the registry entry before retiring the worker, so
                    // a request or wait refused by a closed, replaced or unregistered
                    // worker is a stale-handle refusal.
                    try await requireCurrentMatrixWorker(worker, closed: worker.isClosed(), for: handle)
                    throw error
                }
                let tier: MatrixTier
                do {
                    tier = try await worker.wait()
                } catch {
                    try await requireCurrentMatrixWorker(worker, closed: worker.isClosed(), for: handle)
                    throw remapMatrixRefresh(
                        verb: "rebuildDerivedAccelerators", estateID: handle.estateUUID.uuidString, error: error)
                }
                try await requireCurrentMatrixWorker(worker, closed: worker.isClosed(), for: handle)
                // Worker retirement wins over draining: close removes the registry
                // entry, then sets draining, before any await, so the registry check
                // above refuses a closing handle first; the draining check here is
                // for a live drain.
                if mountStates[handle] == .quiesced || mountStates[handle] == .draining {
                    throw GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)
                }
                // A coalesced pass can have a different decay clock. Its wait retires
                // the slot; request again through the same owner to recompute C and T.
                guard tier.decayedAsOfMs == nowMs else { continue }
                matrixTiers[handle] = tier
                break
            }
        }
        // The vector sidecar is flushed here, not by the matrix worker.
        if !frozen, !matrixFrozenHandles.contains(handle), let vectors = vectorStores[handle] {
            do { try await vectors.flush() }
            catch {
                GLKLog.kit.error("matrix refresh: vector sidecar flush failed: \(error.localizedDescription, privacy: .public)")
            }
        }
    }

    private func requireCurrentMatrixWorker(
        _ worker: MatrixRefreshWorker, closed: Bool, for handle: EstateHandle
    ) throws {
        guard registry[handle] != nil, !closed, matrixRefreshWorkers[handle] === worker else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
    }
}
