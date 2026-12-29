// DeltaType.swift
//
// Part of delta feature analysis; the overview is in DeltaFeatureExtractor.swift.

import Foundation

/// Trajectory classification for a feature's value sequence across memories.
/// Raw values are the canonical string form carried in DistillationOutput.deltaType.
/// Neither port writes a `[DIST|` header (SUBSTRATEML_SPEC § 5.24.4).
public enum DeltaType: String, Sendable, Codable, Equatable {
    case `static`    = "STATIC"
    case convergent  = "CONVERGENT"
    case monotone    = "MONOTONE"
    case oscillating = "OSCILLATING"
    case divergent   = "DIVERGENT"
}
