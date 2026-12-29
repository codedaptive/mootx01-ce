// MootManager+Retention.swift
//
// The retention pass and the runtime-settable retention window.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    // MARK: - Retention

    /// Run one retention pass: roll off samples older than the retention window.
    ///
    /// Computes `cutoff = now - config.retentionWindow` and deletes metric and
    /// event rows with `ts < cutoff`, and also every row in the year-9999
    /// clamp-ceiling second (`9999-12-31T23:59:59Z`), whatever the cutoff. The
    /// cutoff is computed here (the app's own loop may read the clock) and passed
    /// into `StatsStore`'s engine as a parameter — no `Date()` inside the engine.
    ///
    /// - Parameter now: The current time (supplied by the loop; injected in tests).
    /// - Returns: The total number of rows deleted (metrics + events), ceiling-second rows included.
    /// - Throws: `StorageError` on I/O failure or `ManagerError.notStarted`.
    @discardableResult
    public func runRetention(now: Date) async throws -> Int {
        let store = try requireStore()
        // Use the runtime override when the control channel has set one;
        // otherwise the configured default window.
        let cutoff = now.addingTimeInterval(-effectiveRetentionWindow)
        let metricsDeleted = try await store.deleteMetricsBefore(cutoff: cutoff, now: now)
        let eventsDeleted = try await store.deleteEventsBefore(cutoff: cutoff, now: now)
        let total = metricsDeleted + eventsDeleted
        // Record the cutoff this pass applied so /api/config can report it.
        lastRetentionCutoff = cutoff
        logger.info("MootManager retention pass deleted \(total) rows (cutoff \(cutoff))")
        return total
    }

    // MARK: - Retention window (runtime-settable via control channel)

    /// The retention window currently in effect: the runtime override if the
    /// control channel set one, else the configured default.
    public var effectiveRetentionWindow: TimeInterval {
        retentionOverride ?? config.retentionWindow
    }

    /// Set the retention window at runtime (the gated `set retention` verb).
    ///
    /// A non-positive window is rejected — a zero window would roll off all data
    /// on the next pass, and negative is meaningless. The new window takes effect
    /// on the next `runRetention(now:)` and is reflected in `/api/config`.
    ///
    /// The override is persisted to a JSON sidecar file so it survives process
    /// restart. A write failure is logged but does not surface as an error — the
    /// in-process override applies immediately regardless of disk state.
    ///
    /// - Parameter window: The new retention window in seconds (must be > 0).
    /// - Throws: `ManagerError.invalidRetention` if `window <= 0`.
    public func setRetention(window: TimeInterval) throws {
        guard window > 0 else { throw ManagerError.invalidRetention }
        retentionOverride = window
        persistPrefs { $0.retentionWindow = window }
        logger.info("MootManager retention window set to \(window)s")
    }
}
