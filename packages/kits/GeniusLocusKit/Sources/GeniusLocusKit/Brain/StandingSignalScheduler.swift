// Over 150 lines: the actor's stored properties and its designated init stay in the primary declaration.
import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
import LocusKit

// The signals queue is the shared per-estate encrypted queue: the same
// `queue.sqlite` sibling that carries the encode stream. Jobs are isolated
// by `stream_id = "signals"` so the drain path never claims encode (or future
// dreaming) jobs. The queue and, for SQLite estates, the drain lease are built
// by `ensureScheduler` in GeniusLocusKit+ensureScheduler.swift from the estate's `storages[handle]`
// configuration.

/// The standing-signals scheduler — one per estate.
///
/// Architecture: the scheduler owns a single QueueKit instance backed by
/// `PersistenceKitBackend`. Backend selection:
///   - Non-frozen SQLite estate → shared encrypted `queue.sqlite` beside the estate,
///     so standing signals are crash-durable and survive process restarts.
///   - Frozen handles and other backends → transient in-memory backend.
///
/// QueueKit's `drainAvailable(limit:)` claim runs at `.serializable`
/// isolation behind a status guard, so exactly one drainer ever
/// claims a job. That is the single-serial-lane guarantee — no
/// per-signal queues, no parallel signal execution against one
/// estate.
///
/// Responsibilities:
///
/// - Hold the registered signals and their schedules.
/// - On `tick(now:)`, find every signal whose schedule is due,
///   invoke its `emit(context)` closure, enqueue each returned
///   emission as a `Job` on the per-estate queue, then drain the
///   queue serially.
/// - For each drained job, route the emission through the
///   appropriate verb (`propose` / `associate`) on the GLK boundary
///   or surface a diagnostic; record the outcome on the signal's
///   report; notify subscribers.
/// - Maintain status, subscription, and emission count state
///   accessible through the standing-signals API on `GeniusLocusKit`.
///
/// Out of scope: resource budgeting against `ResourceCostEstimate`. The
/// estimate is carried in `SignalReport` for downstream consumers.
///
/// Determinism: the scheduler accepts `now: Date` on every tick call;
/// no `Date()` is read for emission handling. The one exception is the
/// drain lease in `drainAll(now:)`, which reads the wall clock because the
/// lease is infrastructure, not engine state. Same inputs in, same emission
/// ordering out, regardless of wall-clock.
public actor StandingSignalScheduler {

    /// The estate this scheduler serves. One scheduler per estate so
    /// the single-serial-lane decision applies per-estate, never
    /// across estates.
    public let handle: EstateHandle

    /// QueueKit instance backing the serial lane. Backend is selected by
    /// `ensureScheduler` in `GeniusLocusKit+ensureScheduler.swift`.
    /// Internal so the GC sweep in `sweepStaleInFlightJobs`
    /// can call `reclaimInFlight` on the signals queue when its drain lease
    /// is stale.
    internal let queue: QueueKit

    /// Stream-keyed drain lease for SQLite estates. `nil`
    /// for InMemory estates (single-process, no cross-process contention).
    /// The scheduler holds the lease so `GeniusLocusKit` can release it on close.
    internal let drainLease: DrainLease?

    /// HLC generator used to stamp jobs. The scheduler does not need
    /// the HLC for ordering (jobs are drained in FIFO order from
    /// QueueKit per spec §10), but every QueueKit `Job` carries an
    /// HLC, so the scheduler holds a generator and feeds it.
    /// `var` because `HLCGenerator.send(now:)` is `mutating`; the
    /// actor isolation serialises every mutation.
    internal var hlcGenerator: HLCGenerator

    /// Stream identifier used on every job the scheduler enqueues.
    /// Fixed as `"signals"` so the signals
    /// drainer never claims encode or future dreaming jobs that share
    /// the same `queue.sqlite`.
    internal let streamID: StreamID

    /// Registered signals, keyed by SignalID. Holds the spec including
    /// the `emit` closure.
    internal var signals: [SignalID: SignalSpec] = [:]

    /// When each signal last completed an emit run. Used by interval
    /// triggers to compute next-due, and surfaced in `SignalReport.lastRunAt`.
    internal var lastRunAt: [SignalID: Date] = [:]

    /// When each signal last produced at least one emission. Distinct
    /// from `lastRunAt`: a signal that runs but returns no emissions
    /// still updates `lastRunAt` but not `lastEmittedAt`.
    internal var lastEmittedAt: [SignalID: Date] = [:]

    /// Current state machine position per signal.
    internal var states: [SignalID: SignalState] = [:]

    /// Total emissions produced per signal over the kit's lifetime.
    internal var emissionCount: [SignalID: Int] = [:]

    /// Up to N most-recent diagnostic reports per signal, surfaced via
    /// `signalStatus`. Bounded so the report does not grow without
    /// limit.
    internal var recentDiagnostics: [SignalID: [DiagnosticReport]] = [:]

    /// Up to N most-recent route outcomes per signal, surfaced via
    /// `signalStatus` so the application can audit dispatch decisions.
    internal var recentOutcomes: [SignalID: [SignalRouteOutcome]] = [:]

    /// Per-signal subscriber callbacks, keyed by SubscriptionID.
    internal var subscribers: [SignalID: [SubscriptionID: @Sendable (SignalEmission) -> Void]] = [:]

    /// Audit trail of every emission the scheduler has drained, in
    /// order. Used by the serial-ordering test and surfaced via
    /// `drainHistory` for diagnostics. Bounded by the same retention
    /// policy as `recentOutcomes` so memory growth stays bounded
    /// during long-running estates.
    internal var drainOrderLog: [(signalID: SignalID, classTag: String)] = []

    /// Bound for `recentDiagnostics`, `recentOutcomes`, and `drainOrderLog`.
    /// Earlier entries are dropped when the bound is exceeded.
    internal static let retention = 64

    /// Routing surface for the `propose` and `associate` verbs. The
    /// scheduler receives this from `GeniusLocusKit.ensureScheduler` so it
    /// can call back into the actor without re-entering its
    /// isolation directly. A thrown error is recorded as `routeFailed`.
    internal let dispatcher: SignalDispatcher

    /// Construct a scheduler for one estate.
    ///
    /// The caller is responsible for building the `QueueKit` backend and
    /// (optionally) the `DrainLease` before constructing the scheduler.
    /// `ensureScheduler(for:)` in `GeniusLocusKit+ensureScheduler.swift` selects the backend
    /// based on the handle and estate's storage configuration:
    ///   - Non-frozen SQLite estate → `PersistenceKitBackend` over `queue.sqlite` sibling
    ///   - Frozen handle or other backend → `PersistenceKitBackend` over `InMemoryStorage`
    ///
    /// Not async itself — schema is applied before the queue is passed in.
    ///
    /// - Parameters:
    ///   - handle: The estate this scheduler serves.
    ///   - hlcGenerator: HLC stamp generator for queue job ordering.
    ///   - dispatcher: Routing surface for `propose` and `associate` emissions.
    ///   - queue: Pre-built QueueKit instance (schema already open).
    ///   - drainLease: Stream-keyed drain lease for non-frozen SQLite estates;
    ///     nil for transient lanes (no cross-process contention needed).
    public init(
        handle: EstateHandle,
        hlcGenerator: HLCGenerator,
        dispatcher: SignalDispatcher,
        queue: QueueKit,
        drainLease: DrainLease? = nil
    ) {
        self.handle = handle
        self.hlcGenerator = hlcGenerator
        self.streamID = StreamID(rawValue: "signals")
        self.dispatcher = dispatcher
        self.queue = queue
        self.drainLease = drainLease
        GLKLog.standingSignalScheduler.debug("StandingSignalScheduler opened for estate \(handle.estateUUID, privacy: .public)")
    }
}
