// LinguisticPipelineMode.swift
//
// The compile-time mode of the linguistic pipeline, read by `NeuronKit.linguisticPipelineMode` (NeuronKit.swift).

import Foundation
import EideticLib

/// The compile-time mode of the linguistic pipeline. Recorded in
/// the estate manifest so callers can audit and federate
/// accordingly.
public enum LinguisticPipelineMode: String, Sendable, Codable {
    /// Deterministic in-tree pipeline. Conformance-gated.
    /// Federation-compatible.
    case deterministicReference = "deterministic-reference"

    /// Apple NaturalLanguage acceleration path.
    /// Federation-disabled. Faster on Apple hardware for some
    /// operations.
    case appleNLAccel = "apple-nl-accel"
}
