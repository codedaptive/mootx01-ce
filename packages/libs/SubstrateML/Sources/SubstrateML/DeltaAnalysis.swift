// DeltaAnalysis.swift
//
// Part of delta feature analysis; the overview is in DeltaFeatureExtractor.swift.

import Foundation

/// Result of delta feature analysis for a single feature across a memory cluster.
/// terminalValue is always the most recent observation's string representation.
/// slope is the average per-step diff, defined only for a MONOTONE numerical
/// sequence of two or more observations. It is nil for every other
/// classification (STATIC, OSCILLATING and DIVERGENT included), for
/// categorical sequences, and for single-observation sequences.
/// convergenceScore is C = k/M for categorical CONVERGENT and DIVERGENT; 1.0 for
/// STATIC and numerical MONOTONE; 0.0 for OSCILLATING and numerical DIVERGENT.
public struct DeltaAnalysis: Sendable, Equatable {
    public let deltaType: DeltaType
    /// String representation of the most recent value in the sequence.
    public let terminalValue: String
    /// C = k/M (trailing matches to terminal) for categorical CONVERGENT and DIVERGENT;
    /// 1.0 for STATIC and numerical MONOTONE; 0.0 for OSCILLATING and numerical DIVERGENT.
    public let convergenceScore: Float32
    /// Average per-step difference; non-nil only for MONOTONE numerical sequences.
    public let slope: Float32?
    /// Composite confidence used by Stage 2.5 promotion logic.
    public let confidence: Float32

    public init(
        deltaType: DeltaType,
        terminalValue: String,
        convergenceScore: Float32,
        slope: Float32?,
        confidence: Float32
    ) {
        self.deltaType = deltaType
        self.terminalValue = terminalValue
        self.convergenceScore = convergenceScore
        self.slope = slope
        self.confidence = confidence
    }
}
