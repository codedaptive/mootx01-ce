// CloudKitSyncEngine.swift
//
// Over 150 lines: the initialisers and the methods that use the private stored
// properties (enable, disable, nudge, pollSchedulerForTesting) must stay in the class.
//
// CloudKit-backed sync. A generalized SyncCoordinator
// pattern: setup zone, push pending local changes,
// pull remote changes since last token,
// apply via PersistenceKit. Zone subscriptions are opt-in: the host app calls
// registerZoneSubscription().
//
// ConvergenceKit-CloudKit listens to StorageObserver for outbound changes
// and queues them for push. On pull, decodes CKRecords into
// DecodedRecord values via CKRecordMapping.decode, then applies through
// rowStore directly (which fires StorageObserver naturally, waking
// downstream watchers).
//
// Engine internals are split across Engine/:
//   CloudKitStateActor.swift      — actor shell and state (enable/disable in CloudKitStateActor+Enable/+Disable.swift)
//   PushCycle.swift               — outbound push path
//   PullCycle.swift               — inbound pull + deletion path
//   ApplyInbound.swift            — conflict-policy apply switch
//   SyncMetaStore.swift           — _ck_sync_meta side table
//   EngineClock.swift             — nowMillis() helper
//   AdaptivePollScheduler.swift   — adaptive tiered poll loop + nudge seam (B-11)

import Foundation
import ConvergenceKit
import PersistenceKit

public final class CloudKitSyncEngine: SyncEngine, Sendable {
    let stateActor: CloudKitStateActor
    let containerIdentifier: String?
    /// Runs enable and disable one at a time, in arrival order; the last call that takes
    /// effect decides the state, and an enable on an enabled engine throws alreadyEnabled.
    ///
    /// A call queued behind a disable waits as long as that disable does, and disable
    /// waits for any observer suspended in the outbound authorizer and for a poll pull in
    /// flight. A host hook that runs inside enable or disable (the outbound authorizer,
    /// reached through a capture disable awaits; postApplyIntegrityHook and
    /// postApplyCommitBarrier in enable's skew replay), or inside a poll pull
    /// (postApplyIntegrityHook, postApplyCommitBarrier), must not call enable or disable on
    /// the same engine: it would wait on its own turn.
    let lifecycleGate = LifecycleGate()

    // Holds the active AdaptivePollScheduler behind an actor seam so
    // CloudKitSyncEngine remains Sendable. Nil when polling is not enabled.
    // enable sets it and disable clears it, each inside one turn of
    // lifecycleGate, so their scheduler start and stop never interleave.
    private let _schedulerBox = SchedulerBox()

    // Whether enable() should auto-start a default AdaptivePollScheduler.
    //
    // WHY default false: existing tests (for example TwoEstateFixture) call enable()
    // and then drive push/pull manually. Auto-starting
    // a poll loop in those tests would race against manual pull() calls and break
    // deterministic assertion windows. Set true only in host-app targets that hold
    // a running RunLoop and want background inbound polling.
    private let _autoStartPolling: Bool

    /// Test seam: when non-nil, `enable()` gives its AdaptivePollScheduler this sleep
    /// instead of the scheduler's default `Task.sleep`. Only the internal test
    /// initialiser sets it; both public initialisers leave it nil.
    private let _schedulerSleep: SchedulerSleepFn?

    /// Construct with a container identifier. Pass nil to use
    /// `CKContainer.default()` at enable() time (requires the host
    /// app to declare an iCloud entitlement). The container is
    /// not resolved until enable() so the engine can be
    /// instantiated in unit tests without iCloud configuration.
    ///
    /// - Parameters:
    ///   - containerIdentifier: iCloud container to use. Nil → default container.
    ///   - enablePolling: When true, `enable()` starts an `AdaptivePollScheduler`
    ///     that automatically polls for inbound changes using the adaptive tier
    ///     cadence defined in `PollTierPolicy`. Default false so existing tests
    ///     that drive push/pull manually are not affected.
    public init(containerIdentifier: String? = nil, enablePolling: Bool = false) {
        self.containerIdentifier = containerIdentifier
        self.stateActor = CloudKitStateActor(containerIdentifier: containerIdentifier)
        self._autoStartPolling = enablePolling
        self._schedulerSleep = nil
    }

    /// Construct an engine with the product-selected SecretSync digester.
    ///
    /// This overload preserves the generic sync initializer and behavior. The
    /// digester is injected into the isolated SecretSync reconstruction/CAS
    /// path; ConvergenceKitCloudKit still performs no key custody or crypto.
    public init(
        containerIdentifier: String? = nil,
        enablePolling: Bool = false,
        secretSyncDigester: any SecretSyncDigesting
    ) {
        self.containerIdentifier = containerIdentifier
        self.stateActor = CloudKitStateActor(
            containerIdentifier: containerIdentifier,
            secretSyncDigester: secretSyncDigester
        )
        self._autoStartPolling = enablePolling
        self._schedulerSleep = nil
    }

    /// Test seam: construct an engine whose poll scheduler sleeps with `schedulerSleep`.
    ///
    /// Not part of the public surface. A poll-loop test passes a sleep that never returns
    /// on its own, so the loop ends only when its scheduler is released or stopped. The
    /// public initialisers leave the scheduler's default sleep in place.
    ///
    /// - Parameters:
    ///   - containerIdentifier: iCloud container to use. Nil → default container.
    ///   - enablePolling: When true, `enable()` starts the poll scheduler.
    ///   - schedulerSleep: The sleep the scheduler uses between polls.
    init(
        containerIdentifier: String? = nil,
        enablePolling: Bool = false,
        schedulerSleep: @escaping SchedulerSleepFn
    ) {
        self.containerIdentifier = containerIdentifier
        self.stateActor = CloudKitStateActor(containerIdentifier: containerIdentifier)
        self._autoStartPolling = enablePolling
        self._schedulerSleep = schedulerSleep
    }

    /// Takes effect in its turn of `lifecycleGate`, after every enable or disable that arrived at the gate before it.
    /// The poll scheduler, when enabled, starts inside the same turn.
    public func enable(manifest: SyncManifest, storage: any Storage) async throws {
        try await lifecycleGate.withTurn {
            try await stateActor.enable(manifest: manifest, storage: storage)
            guard _autoStartPolling else { return }
            // The scheduler's pull closure calls this engine's pull() method. The
            // closure captures a weak reference so there is no retain cycle between
            // the engine and the scheduler.
            //
            // gcFn: after each successful pull the scheduler calls gcIfDue on the
            // state actor with the scheduler's current nowMs value. The state actor
            // checks whether the daily GC interval has elapsed and runs
            // TombstoneGC.compact for _ck_sync_meta if so.
            let pull: SchedulerPullFn = { [weak self] in
                guard let self else { return .empty }
                return try await self.pull()
            }
            let gcFn: SchedulerGCFn = { [weak self] nowMs in
                guard let self else { return }
                try await self.stateActor.gcIfDue(nowMs: nowMs)
            }
            // The test seam supplies the sleep; otherwise the scheduler's default sleep is used.
            let scheduler: AdaptivePollScheduler
            if let schedulerSleep = _schedulerSleep {
                scheduler = AdaptivePollScheduler(pull: pull, sleep: schedulerSleep, gcFn: gcFn)
            } else {
                scheduler = AdaptivePollScheduler(pull: pull, gcFn: gcFn)
            }
            await _schedulerBox.set(scheduler)
            await scheduler.start()
        }
    }

    /// Disables in its turn of `lifecycleGate`, after every enable or disable that arrived at the gate before it.
    public func disable() async throws {
        await lifecycleGate.withTurn {
            // The poll loop is cancelled and awaited, a pull already in flight
            // included, before the state actor tears down (SPEC I-2).
            await _schedulerBox.get()?.stopAndWait()
            await _schedulerBox.set(nil)
            await stateActor.disable()
        }
    }

    public func push() async throws -> SyncReceipt {
        try await stateActor.push()
    }

    public func pull() async throws -> SyncReceipt {
        try await stateActor.pull()
    }

    public var state: SyncState {
        get async { await stateActor.currentState }
    }

    // MARK: - Accelerator surface (B-11)

    /// Nudge: fire an immediate inbound pull and reset the poll tier to fast.
    ///
    /// This is THE SEAM for external accelerators (SPEC B-11, INTERFACE § 2).
    /// It is called by `handleRemoteNotification(userInfo:)` (the CloudKit
    /// silent-push wake, which emits `remoteWakeReceived` first) and by any
    /// caller that holds the engine. The outbox drain debouncer's trigger calls
    /// `push()` and does not call nudge().
    ///
    /// If a scheduler is active, nudge() delegates to it (interrupt sleep + pull).
    /// If no scheduler is running (enablePolling: false), nudge() fires a one-shot
    /// pull directly — callers can use it as a manual accelerator even without
    /// background polling active.
    public func nudge() async {
        if let scheduler = await _schedulerBox.get() {
            await scheduler.nudge()
        } else {
            // No scheduler running: fire a direct pull as a one-shot accelerator.
            _ = try? await pull()
        }
    }

    /// Test seam: the poll scheduler this engine holds, or nil when none is running.
    ///
    /// Not part of the public surface. A poll-loop test takes a weak reference through
    /// this accessor to observe when the scheduler is released.
    func pollSchedulerForTesting() async -> AdaptivePollScheduler? {
        await _schedulerBox.get()
    }
}
