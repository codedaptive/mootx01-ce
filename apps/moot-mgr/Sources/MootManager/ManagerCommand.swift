// ManagerCommand.swift
//
// A parsed moot-mgr CLI command; `ManagerCLI.parse` produces it.

import Foundation

// MARK: - ManagerCommand

/// A parsed moot-mgr CLI command.
public enum ManagerCommand: Sendable, Equatable {
    /// Set the global monitoring switch ON (the broadcast signal).
    case monitoringOn
    /// Set the global monitoring switch OFF.
    case monitoringOff
    /// Print the current monitoring state ("ON"/"OFF").
    case monitoringStatus
    /// Run one retention pass now (roll off samples older than the window).
    case retentionRun
    /// Print the full read/status surface (totals, by-dropbox, by-estate,
    /// recent events, store health).
    case status
    /// Run the resident host: own the store, serve the loopback HTTP read-API
    /// and the gated UDS control channel, and run the retention loop until the
    /// process is terminated (BUG-5). This is the long-running surface; the other
    /// commands are one-shot. Handled by the executable's `main`, not by
    /// `ManagerCLI.run` (which covers only one-shot store operations).
    case serve
    /// Print usage text.
    case help
}
