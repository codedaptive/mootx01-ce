// ConflictCueKind.swift
//
// Part of the lexical conflict screen; the overview is in ConflictCue.swift.

import Foundation

/// The kind of lexical conflict evidence found between two strings.
public enum ConflictCueKind: String, Sendable, Equatable {
    /// Same token template, differing only in digit-bearing positions.
    case valueDivergence = "value_divergence"
    /// Same content with a negation cue on exactly one side.
    case negationAsymmetry = "negation_asymmetry"
    /// Revision/supersession marker over substantially similar content.
    case markerRevision = "marker_revision"
    /// Shared leading anchor with word-valued (digit-free) divergent
    /// tails on both sides — mutually exclusive word values over the
    /// same subject ("works at Acme Robotics" vs "works at Northwind
    /// Analytics"). Score is structurally clamped below
    /// `ConflictCue.strongThreshold`; see `evaluate`.
    case wordExclusion = "word_exclusion"
    /// No conflict evidence.
    case none = "none"
}
