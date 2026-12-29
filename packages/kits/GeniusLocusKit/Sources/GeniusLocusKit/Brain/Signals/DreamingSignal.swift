import Foundation
import LocusKit

/// Dreaming daemon — architecture spec §11.2 row 1, cookbook §15
/// (the dreaming-daemon update rules).
///
/// What it does: runs the supplied dreaming daemon cycle and emits exactly
/// one `diagnostic` per fire, summarising the completed cycle or recording
/// its error in the signal's `recentDiagnostics` without silencing it.
/// With no daemon wired, `defaultSpec()` emits a not-wired diagnostic;
/// no cycle runs.
///
/// What it does NOT do: emit `propose` or persist proposals itself. The
/// daemon writes proposals once via `EstateDreamingSink`, through the
/// propose verb boundary. The daemon cycle is supplied by the caller
/// through `spec(daemonCycle:)` — the caller constructs a `DreamingDaemon`
/// (NeuronKit) with production adapters (`EstateDreamingReader` +
/// `EstateDreamingSink`) and wraps
/// `daemon.triggerDreamingCycle(now:sessionID:).proposalsEmitted.count` in
/// the closure, with a session id the caller supplies per cycle.
/// GeniusLocusKit cannot import NeuronKit (circular package dependency),
/// so the closure connects the two packages.
public enum DreamingSignal {

    /// Default cadence in seconds.
    public static let defaultCadenceSeconds: TimeInterval = 86_400

    /// Stable name surfaced in `SignalReport.name`.
    public static let signalName = "dreaming-daemon"

    /// Build a signal spec that invokes the dreaming daemon on each fire.
    ///
    /// The `daemonCycle` closure is called with the scheduler's `now` and
    /// returns the number of proposals the daemon emitted. Zero is correct
    /// when the estate has no co-occurrence candidates to mine. On error, the
    /// closure's throw is caught and surfaced as a `.diagnostic` emission so
    /// the scheduler's signal log records the failure without silencing the
    /// signal.
    ///
    /// **Single-write invariant:** the daemon writes proposals directly to
    /// the estate via `EstateDreamingSink.propose` (which calls `kit.propose`).
    /// The scheduler MUST NOT re-dispatch those same frames — doing so would
    /// write each proposal twice. The closure therefore returns a count (not
    /// frames), and the signal emits a diagnostic summarising the cycle rather
    /// than re-issuing `SignalEmission.propose` for frames already persisted.
    ///
    /// **Usage:** construct a `DreamingDaemon` (NeuronKit) once with production
    /// adapters and capture it in the closure:
    ///
    ///     let reader = EstateDreamingReader(handle: handle, kit: kit)
    ///     let sink   = EstateDreamingSink(handle: handle, kit: kit)
    ///     let store  = InMemoryDreamingPolicyStore()
    ///     let daemon = NeuronKit.dreamingDaemon(reader: reader, sink: sink, policyStore: store)
    ///     let spec   = DreamingSignal.spec { now in
    ///         let sessionID = UUID().uuidString.lowercased()  // minted by the caller, once per cycle
    ///         return try await daemon.triggerDreamingCycle(
    ///             now: now, sessionID: sessionID).proposalsEmitted.count
    ///     }
    ///     let id = try await kit.registerStandingSignal(spec, in: handle, now: now)
    ///
    /// The daemon is an actor; re-entry is prevented by actor isolation and the
    /// scheduler's `.single` concurrency policy, which together guarantee at most
    /// one cycle runs at a time per estate.
    public static func spec(
        daemonCycle: @escaping @Sendable (Date) async throws -> Int
    ) -> SignalSpec {
        SignalSpec(
            name: signalName,
            trigger: .interval(seconds: defaultCadenceSeconds),
            freshnessTarget: defaultCadenceSeconds * 2,
            concurrencyPolicy: .single,
            emit: { context in
                do {
                    let proposalCount = try await daemonCycle(context.now)
                    // The daemon already persisted proposals via EstateDreamingSink.
                    // The scheduler must NOT re-dispatch them — that would be a
                    // double-write. Instead, emit a single diagnostic summarising
                    // the cycle so the signal report records activity.
                    return [.diagnostic(DiagnosticReport(
                        title: "dreaming-daemon.cycle.complete",
                        detail: "proposals emitted this cycle: \(proposalCount)",
                        observedAt: context.now))]
                } catch {
                    // Surface daemon errors as a diagnostic rather than crashing
                    // the scheduler's drain loop. The error appears in the signal's
                    // recentDiagnostics so the application can observe cycle failures.
                    return [.diagnostic(DiagnosticReport(
                        title: "dreaming-daemon.cycle.error",
                        detail: "\(error)",
                        observedAt: context.now))]
                }
            })
    }

    /// Build a diagnostic-only signal spec for an unwired dreaming daemon.
    ///
    /// Each fire records that no daemon is wired and no cycle ran. The signal
    /// keeps the live spec's cadence, freshness target, and concurrency policy.
    public static func defaultSpec() -> SignalSpec {
        SignalSpec(
            name: signalName,
            trigger: .interval(seconds: defaultCadenceSeconds),
            freshnessTarget: defaultCadenceSeconds * 2,
            concurrencyPolicy: .single,
            emit: { context in
                [.diagnostic(DiagnosticReport(
                    title: "dreaming-daemon.not-wired",
                    detail: "no dreaming daemon is wired to this signal; no cycle ran",
                    observedAt: context.now))]
            })
    }
}
