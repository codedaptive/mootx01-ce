import Foundation

/// Recall-trace write signal: drives the background writer that moves
/// queued `recall-trace` jobs into `recall_trace` (GENIUSLOCUSKIT_SPEC
/// "Reward traces leave the reply path").
///
/// Not in the default standing-signal set: the host registers it with a
/// closure over `GeniusLocusKit.writeQueuedRecallTraces(_:now:)`. Until a
/// host does, the readers' drain (`drainRecallTraces`) still writes every
/// queued job before a read.
///
///     let spec = RecallTraceWriteSignal.spec { now in
///         try await kit.writeQueuedRecallTraces(handle, now: now)
///     }
///     let id = try await kit.registerStandingSignal(spec, in: handle, now: now)
public enum RecallTraceWriteSignal {

    /// Cadence in seconds: 30, the REM-ALPHA row and the Calm scheduling
    /// back-off base, so queued traces wait at most one tick while the
    /// estate is quiet.
    public static let defaultCadenceSeconds: TimeInterval = 30

    /// Stable name surfaced in `SignalReport.name`.
    public static let signalName = "recall-trace-write"

    /// Build a signal spec that runs one writer pass per fire.
    ///
    /// - Parameter writeCycle: async closure running the pass with the
    ///   scheduler's `now`; the host wraps `kit.writeQueuedRecallTraces(_:now:)`.
    ///   An error is caught and surfaced as a `.diagnostic` emission, so the
    ///   scheduler's drain loop continues.
    /// - Returns: An interval spec (30 s, freshness 60 s, `.single`) that
    ///   emits `recall-trace-write.complete` or `recall-trace-write.error`.
    public static func spec(
        writeCycle: @escaping @Sendable (Date) async throws -> RecallTraceWriteReport
    ) -> SignalSpec {
        SignalSpec(
            name: signalName,
            trigger: .interval(seconds: defaultCadenceSeconds),
            freshnessTarget: defaultCadenceSeconds * 2,
            concurrencyPolicy: .single,
            emit: { context in
                do {
                    let report = try await writeCycle(context.now)
                    return [.diagnostic(DiagnosticReport(
                        title: "recall-trace-write.complete",
                        detail: "jobsWritten=\(report.jobsWritten) rowsWritten=\(report.rowsWritten) "
                            + "jobsHeld=\(report.jobsHeld) transactions=\(report.transactions) "
                            + "gaveWay=\(report.gaveWay) deferred=\(report.deferred)",
                        observedAt: context.now))]
                } catch {
                    return [.diagnostic(DiagnosticReport(
                        title: "recall-trace-write.error",
                        detail: "\(error)",
                        observedAt: context.now))]
                }
            })
    }
}
