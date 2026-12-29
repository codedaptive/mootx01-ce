// ResidencyHint.swift
//
// Whether kits hold computed indexes in heap or load them on demand.

import Foundation

/// Controls whether kits hold computed indexes in heap between queries
/// or load from the durable store on demand.
public enum ResidencyHint: Sendable, Equatable {
    /// Indexes loaded from the durable store on demand; the OS page cache
    /// manages RAM residency. Float NN search scans the SQLite table directly
    /// on every query. Use when heap pressure outweighs query latency.
    case diskBacked
    /// All indexes cached in the process heap for minimum query latency.
    /// The float-lane index is built lazily on first query per model and evicted
    /// automatically under critical memory pressure, falling back to the table
    /// scan. Default for all production estates.
    case ramResident
}
