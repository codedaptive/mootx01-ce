
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
import QueueKit
import SubstrateTypes
import LocusKit

public extension GeniusLocusKit {
    /// Periodic GC sweep: reclaim stale in-flight jobs for streams whose drainer
    /// has died without the daemon restarting (the mid-run worker death case).
    ///
    /// Called by `AutonomicGovernor.tick()` on each GC cadence interval (default
    /// one governor tick ≈ 5 s). For each stream on the estate's queue:
    ///   1. Probe whether the stream's DrainLease is stale (no live holder).
    ///   2. If stale AND cur jobs exist for that stream, reset them to "new".
    ///
    /// The safety guarantee is the same as on-mount reclaim: a stale lease means
    /// the prior holder's heartbeat has not been refreshed within the TTL (15 s),
    /// so the holder is presumed dead. A live drainer refreshes its lease every 5 s
    /// (well inside TTL), so `isHeldByOther` returning false is never a false alarm
    /// for a healthy drainer. The probe uses a fresh ephemeral DrainLease (owner =
    /// "gc-probe-<handle-uuid>") which is never written — it is read-only.
    ///
    /// Covered streams:
    ///   - "dreaming": the `mootx01 dream` one-shot process acquires a dreaming
    ///     lease per run; a killed dream process leaves its lease stale after TTL.
    ///   - "signals": the resident `StandingSignalScheduler` holds the signals lease;
    ///     checked here for completeness (the single-process in-memory variant
    ///     never needs reclaim; the SQLite variant may on a rare multi-process restart).
    ///
    /// The "encode" stream is NOT swept here: the encode drainer is a background
    /// task inside the same resident process (CorpusKit's `ingestDrainPass` worker).
    /// When it dies, the process restarts entirely, triggering the on-mount reclaim
    /// in `mountIngestQueue`. A mid-run encode-worker death in a live process would
    /// mean the entire actor crashed, which also restarts. No separate periodic
    /// sweep needed for encode.
    ///
    /// Non-fatal: sweep errors are logged and never propagate to the governor tick.
    func sweepStaleInFlightJobs(for handle: EstateHandle, now: Date) async {
        // Derive the estate directory for probe lease files (same location as the
        // real drain leases). Only applicable to SQLite-backed estates — in-memory
        // estates are single-process and never have stale leases. A handle not
        // in the registry (closed, never opened, or mid-close) is skipped.
        //
        // `queueSibling(filename:)` returns an `EstateConfiguration` whose `.backend`
        // is `.sqlite(url:busyTimeout:)`. We extract the URL via the local
        // `BackendConfiguration.sqliteURL` helper (private to this file, at the bottom).
        guard registry[handle] != nil, let cfg = storages[handle]?.configuration,
              case .sqlite = cfg.backend,
              let siblingCfg = try? cfg.queueSibling(filename: "queue.sqlite"),
              let estateDir = siblingCfg.backend.sqliteURL?.deletingLastPathComponent()
        else { return }

        // Stable probe owner token: a GC probe never heartbeats, so its unique
        // identity across calls is fine. Using the handle UUID makes the token
        // deterministic for the same estate across ticks (no UUID() per tick).
        let probeOwner = "gc-probe-\(handle.estateUUID.uuidString)"

        // ── "dreaming" stream ──────────────────────────────────────────────────
        // A `mootx01 dream` process that is killed mid-cycle leaves its "dreaming"
        // lease stale after TTL = 15 s. Probe whether any live dreamer holds the
        // lease; if not and cur rows exist, reclaim them.
        if let dreamQueue = dreamingQueues[handle] {
            let dreamProbe = DrainLease(directory: estateDir, stream: "dreaming",
                                       instanceToken: probeOwner)
            // `isHeldByOther` reads the lease file and returns true only when
            // ANOTHER owner's heartbeat is within TTL. If false: either no lease
            // file exists (never had a dreamer) or the lease is stale (dreamer
            // died) or this probe IS the holder (impossible — we never wrote it).
            // In all three cases it is safe to reclaim.
            if !dreamProbe.isHeldByOther(now: now) {
                do {
                    let n = try await dreamQueue.reclaimInFlight(
                        stream: StreamID(rawValue: "dreaming"))
                    if n > 0 {
                        GLKLog.kit.info(
                            "DreamingQueueAPI GC sweep: reclaimed \(n) orphaned dreaming job(s) for estate \(handle.estateUUID, privacy: .public) — prior dreamer lease stale")
                    }
                } catch {
                    GLKLog.kit.error(
                        "DreamingQueueAPI GC sweep: dreaming reclaim failed for estate \(handle.estateUUID, privacy: .public): \(error.localizedDescription, privacy: .public)")
                }
            }
        }

        // ── "signals" stream ───────────────────────────────────────────────────
        // The StandingSignalScheduler holds a signals DrainLease when the estate is
        // SQLite-backed. If the scheduler's process crashes, its lease goes stale.
        // In a resident process the scheduler is long-lived, so this is only a guard
        // for the edge case where the scheduler task is stopped without process exit.
        if let signalQueue = schedulers[handle]?.queue {
            let signalProbe = DrainLease(directory: estateDir, stream: "signals",
                                        instanceToken: probeOwner)
            if !signalProbe.isHeldByOther(now: now) {
                do {
                    let n = try await signalQueue.reclaimInFlight(
                        stream: StreamID(rawValue: "signals"))
                    if n > 0 {
                        GLKLog.kit.info(
                            "DreamingQueueAPI GC sweep: reclaimed \(n) orphaned signals job(s) for estate \(handle.estateUUID, privacy: .public) — signals lease stale")
                    }
                } catch {
                    GLKLog.kit.error(
                        "DreamingQueueAPI GC sweep: signals reclaim failed for estate \(handle.estateUUID, privacy: .public): \(error.localizedDescription, privacy: .public)")
                }
            }
        }
    }
}

private extension BackendConfiguration {
    /// Extract the SQLite file URL from a `.sqlite` backend configuration.
    /// Returns nil for `.inMemory` and `.postgres` backends.
    ///
    /// Each file keeps its own private copy so the property is scoped to its
    /// file — Swift `private` extensions are file-scoped, not module-scoped.
    var sqliteURL: URL? {
        if case let .sqlite(url, _) = self { return url }
        return nil
    }
}
