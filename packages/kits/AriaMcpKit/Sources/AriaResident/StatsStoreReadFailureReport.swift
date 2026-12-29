// StatsStoreReadFailureReport.swift
import Foundation

/// Receives one message per failed StatsStore read at a site whose caller's
/// type forces a fallback value (a non-throwing governor closure,
/// `MonitoringControl.read() -> Bool?`). The site keeps its fallback and passes
/// the failure here, so the error is reported rather than dropped. Production
/// sites default to `EstateHost.stderrReadFailureReport`; tests inject a
/// collector.
typealias StatsStoreReadFailureReport = @Sendable (String) -> Void
