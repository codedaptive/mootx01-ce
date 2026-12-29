// SyncEngineEntry.swift
//
// The per-estate sync engine record GeniusLocusKit stores.

import ConvergenceKit
import Foundation
import OSLog

// MARK: - SyncEngineEntry

/// A paired sync engine and its human-readable backend label.
///
/// Stored in `GeniusLocusKit.syncEngines[handle]`. The `backendName` is set
/// once at registration and is immutable for the engine's lifetime on that handle.
/// Re-registering replaces the entry entirely.
struct SyncEngineEntry {
    /// The active sync engine, erased to the `SyncEngine` existential.
    let engine: any SyncEngine
    /// Human-readable backend label: "none", "cloudkit", or "federation".
    /// Callers supply this because GLK cannot recover the concrete type name
    /// from `any SyncEngine` without importing the backend-specific modules.
    let backendName: String
}
