// resetIntellectus.swift
//
// Restores the process-wide Intellectus state after a telemetry test.

import IntellectusLib

/// Restore global Intellectus state to (disabled, NoOpSink).
/// Called from every test via defer so a throwing test still cleans up.
func resetIntellectus() {
    Intellectus.setEnabled(false)
    Intellectus.install(sink: NoOpSink.shared)
}
