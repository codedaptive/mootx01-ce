// PersistenceStatsSink.swift
//
// StatsSink conformance backed by a StatsStore (SQLiteStorage).
//
// Over 150 lines: the sink is one type whose members share its private
// state (store, dropboxID, logger, inFlight, refusals). Its two helpers are
// in NotOpenRefusalTracker.swift and InFlightCounter.swift.
//
// Design:
//
//   1. The sink receives StatSample values from Intellectus.report(_:).
//   2. On each receive(_:), it checks the store's monitoring flag row.
//      Unless the flag is "1" (including when the row is absent), the sample
//      is discarded and logged at .debug. The flag lives in the store so the
//      manager can switch monitoring off without restarting consumers.
//   3. If the flag is "1", the sample is serialised into the correct
//      table via StatsStore.insertMetric / insertEvent.
//
// Threading model:
//   - `receive(_:)` is called from any thread/task. PersistenceStatsSink
//     dispatches each insert to a Task. The store wraps a SQLiteStorage, a
//     final class that serialises through an actor-isolated SQLiteBackend, so
//     concurrent inserts are safely serialised there.
//   - receive(_:) is synchronous and returns immediately (hot-path
//     requirement per StatsSink protocol docs). Samples arriving while
//     `maxInFlight` inserts are pending are dropped; that is acceptable
//     because stats recording sits off the hot substrate path.
//
// Buffering note:
//   No in-process ring buffer: each admitted sample launches one Task. PersistenceKit
//   opens the store in WAL mode, so readers run beside the writer, and writers
//   from different processes take turns under busy_timeout. Monitoring off/on
//   is enforced per sample via the flag row.
//
// Drop policy:
//   No error from the flag read or an insert propagates — the sink must
//   never crash the substrate. Errors are classified:
//   - The store's not-open refusal (StatsStore.isNotOpenRefusal): the sample
//     is dropped and counted, and ONE .error line is logged per condition —
//     the first refusal after construction or after the last successful flag
//     read. Later refusals in the same condition log nothing, so an unopened
//     or closed store does not flood the log with one line per sample.
//   - Any other error (transient I/O): one .error line per sample, labelled
//     by step ("monitoring flag read failed" or "store write failed").
//   A successful flag read clears the condition, so the next refusal logs
//   again. If the flag is off, the sample is discarded and logged at .debug
//   level (silent to operators by default).

import Foundation
import MootProductIdentity
import OSLog
import IntellectusLib
import PersistenceKit

// MARK: - PersistenceStatsSink

/// A `StatsSink` that persists each `StatSample` to a `StatsStore`.
///
/// Install this sink in `Intellectus` before enabling monitoring:
///
/// ```swift
/// let store = try StatsStore(url: statsDBURL)
/// try await store.open()
/// let sink = PersistenceStatsSink(store: store, dropboxID: "my-app")
/// Intellectus.install(sink: sink)
/// Intellectus.setEnabled(true)
/// ```
///
/// ## On/off signal
///
/// Each `receive(_:)` call dispatches an async Task unless the 64-task
/// in-flight cap is reached, in which case the sample is dropped silently.
/// The Task reads the monitoring flag row first. Unless its value is `"1"`
/// (including when absent), no sample row is written and the discard is logged
/// at `.debug` (the flag read itself is store I/O). The flag is changed through
/// `StatsStore.setMonitoringEnabled(_:)`, which `MootManager`, `ResidentDaemon`
/// and `moot-bridge` call; `"1"` lets samples through.
///
/// ## Buffering
///
/// `receive(_:)` is synchronous and non-blocking. Each admitted sample is
/// dispatched to an unstructured Swift `Task` for async store I/O.
///
/// ## Thread safety
///
/// Conforms to `Sendable` (required by `StatsSink`). The store's mutable
/// state lives inside `StatsStore`; the only mutable state held here is the
/// lock-guarded `InFlightCounter` and the mutex-guarded `NotOpenRefusalTracker`.
public struct PersistenceStatsSink: StatsSink {

    // MARK: - State

    private let store: StatsStore

    /// The dropbox identifier for this consumer.
    ///
    /// Included in every inserted row so the manager can attribute rows
    /// to their source process. Typically the process name + estate ID,
    /// e.g. `"aria-mcp-a7f2e914"`.
    private let dropboxID: String

    private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ObserverSink")

    /// In-flight cap: 64 is generous for realistic workloads (SPEC §8) while
    /// bounding memory during telemetry bursts; arrivals at the cap are dropped.
    private static let maxInFlight = 64
    private let inFlight = InFlightCounter()

    /// Counts not-open refusals and latches their log line once per condition.
    private let refusals = NotOpenRefusalTracker()

    /// The one log line written per not-open condition. Byte-identical to the
    /// Rust port's sink text.
    static let notOpenLogMessage =
        "PersistenceStatsSink: StatsStore refused the sample: not open; samples are dropped until the store is opened"

    /// Samples dropped because the store refused them as not open. Test seam.
    var notOpenRefusalCount: Int { refusals.refusalCount }

    /// Not-open log lines written (one per condition). Test seam.
    var notOpenRefusalLogCount: Int { refusals.logCount }

    // MARK: - Initialisation

    /// Create a `PersistenceStatsSink`.
    ///
    /// - Parameters:
    ///   - store:      The `StatsStore` to write samples to. Open it
    ///                 (`store.open()`) before samples arrive: until then, and
    ///                 after `store.close()`, the store refuses every sample,
    ///                 and the sink drops it and logs the refusal once.
    ///   - dropboxID:  Identifies this consumer in the stats store rows.
    ///                 Use a stable, unique string (e.g. process name + UUID).
    public init(store: StatsStore, dropboxID: String) {
        self.store = store
        self.dropboxID = dropboxID
    }

    // MARK: - StatsSink

    /// Deliver one sample to the store.
    ///
    /// Immediately dispatches an unstructured `Task`, then returns, unless
    /// the 64-task in-flight cap is reached; then the sample is dropped silently.
    /// Inside the Task, the store's monitoring flag row is read first. Unless
    /// the flag is `"1"` (including when absent), the sample is discarded and
    /// logged at `.debug`, with no row written. Otherwise it is serialised into the
    /// appropriate table. Errors are never thrown. A not-open refusal drops
    /// the sample and logs one `.error` line per condition (cleared by the
    /// next successful flag read); any other error logs one `.error` line per
    /// sample, naming the step that failed.
    ///
    /// Called only while `Intellectus.isEnabled` is `true`. The store-level
    /// flag is a second layer: the manager can switch it off without
    /// restarting consumers.
    public func receive(_ sample: StatSample) {
        // In-flight cap: drop the sample when maxInFlight tasks are pending.
        guard inFlight.tryIncrement(cap: Self.maxInFlight) else { return }

        // Capture values for the async Task (Sendable crossing).
        let capturedStore = store
        let capturedDropboxID = dropboxID
        let capturedLogger = logger
        let capturedCounter = inFlight
        let capturedRefusals = refusals

        /// Log a failed step. A not-open refusal is counted and logged once per
        /// condition; any other error is logged per sample with `label`.
        @Sendable func report(_ error: any Error, label: String) {
            if StatsStore.isNotOpenRefusal(error) {
                if capturedRefusals.recordRefusal() {
                    // Fixed text, no caller data: public so it is not redacted.
                    capturedLogger.error("\(Self.notOpenLogMessage, privacy: .public)")
                }
            } else {
                // The step label is a fixed literal (public); the error keeps
                // OSLog's default privacy.
                capturedLogger.error("PersistenceStatsSink: \(label, privacy: .public): \(error)")
            }
        }

        Task {
            defer { capturedCounter.decrement() }

            // Read the store-level flag before any write; it is read per sample.
            let monitoringOn: Bool
            do {
                monitoringOn = try await capturedStore.isMonitoringEnabled()
            } catch {
                report(error, label: "monitoring flag read failed")
                return
            }
            // The store answered, so any not-open condition has ended: the next
            // refusal starts a new condition and logs again.
            capturedRefusals.clearCondition()

            guard monitoringOn else {
                // Debug level: this fires on every receive while monitoring is
                // off, so it would flood info/error logs.
                capturedLogger.debug("PersistenceStatsSink: monitoring off, sample discarded")
                return
            }

            do {
                switch sample {
                case let .metric(name, value, tags, ts):
                    try await capturedStore.insertMetric(
                        name: name,
                        value: value,
                        tags: tags,
                        ts: ts,
                        dropboxID: capturedDropboxID
                    )

                case let .event(kind, nounType, rowID, estate, ts):
                    try await capturedStore.insertEvent(
                        kind: kind.rawValue,
                        nounType: nounType,
                        rowID: rowID,
                        estate: estate,
                        ts: ts,
                        dropboxID: capturedDropboxID
                    )
                }
            } catch {
                // Store errors must not propagate or crash the substrate.
                report(error, label: "store write failed")
            }
        }
    }
}
