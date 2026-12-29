// NounType.swift
//

// NounType enumerates the eight noun categories a substrate row can hold,
// per cookbook §2 (§2.1 plus §2.6 AmbientSample). Raw values are wire-stable
// and must never be renumbered.

import Foundation

/// Noun categories a substrate row can hold. Raw values are the wire
/// encoding and must match the Rust `NounType` discriminants.
public enum NounType: UInt8, Sendable {
    /// Drawer row (raw value 0).
    case drawer = 0
    /// Tunnel row (raw value 1).
    case tunnel = 1
    /// Knowledge-graph fact row (raw value 2).
    case kgFact = 2
    /// Diary entry row (raw value 3).
    case diaryEntry = 3
    /// Proposal row (raw value 4).
    case proposal = 4
    /// Association row (raw value 5).
    case association = 5
    /// Learned-reference row (raw value 6).
    case learnedReference = 6
    /// Ambient-sample row (raw value 7).
    case ambientSample = 7
}
