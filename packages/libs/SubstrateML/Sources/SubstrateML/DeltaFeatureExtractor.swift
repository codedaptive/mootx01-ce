// DeltaFeatureExtractor.swift
//
// Delta feature analysis per SUBSTRATEML_SPEC § 5.24.2.
//
// Analyzes an ordered sequence of (value, timestamp) observations for a
// single feature (REL, ENT, or NUM schema) and classifies the sequence's
// trajectory. Feeds Stage 2.5 of the distillation pipeline, which rescues
// CONVERGENT features that would otherwise fail the structural recurrence
// threshold (df < 2/M). Stage 2.5 feeds categorical sequences only, and
// categorical classification never returns MONOTONE, so CONVERGENT is the
// only class it promotes.
//
// DeltaType classification:
//   STATIC      — all values identical (handled by Stage 2 recurrence threshold)
//   CONVERGENT  — categorical sequence converges to a stable terminal value
//   MONOTONE    — numerical sequence trends monotonically (all diffs the same non-zero sign)
//   OSCILLATING — categorical: period-2 on the last four observations (A→B→A→B, M ≥ 4);
//                 numerical: diffs strictly alternate in sign (M ≥ 3); flag as unstable
//   DIVERGENT   — no classifiable pattern; drop
//
// Used by:
//   DistillationPipeline.run  — Stage 2.5 feature promotion (categorical path)
//
// Specified by: SUBSTRATEML_SPEC § 5.24.2.
//
// Pattern: pure enum namespace, no state, no I/O. Mirrors InformationTheory.swift.

import Foundation

/// Pure namespace for delta feature analysis. No stored state; all methods
/// are deterministic over their inputs. Mirrors the InformationTheory pattern.
public enum DeltaFeatureExtractor {

    // MARK: - Categorical analysis

    /// Classify the trajectory of a categorical observation sequence.
    ///
    /// Detection order (early-exit):
    ///   1. M = 1 → STATIC.
    ///   2. All values identical → STATIC.
    ///   3. M ≥ 4 and period-2 on last 4 observations → OSCILLATING.
    ///   4. C = k/M >= decayLambda → CONVERGENT.
    ///   5. Otherwise → DIVERGENT.
    ///
    /// - Parameters:
    ///   - sequence: Chronologically ordered (value, timestamp) pairs. Oldest first.
    ///   - decayLambda: Convergence threshold on C = k/M. Default 0.5: the trailing
    ///     run of observations equal to the terminal value must cover at least this
    ///     fraction of M for CONVERGENT classification.
    public static func analyzeCategorical(
        sequence: [(value: String, timestamp: Date)],
        decayLambda: Float32 = 0.5
    ) -> DeltaAnalysis {
        let M = sequence.count

        guard M > 1 else {
            let v = sequence.isEmpty ? "" : sequence[0].value
            return DeltaAnalysis(deltaType: .static, terminalValue: v,
                                 convergenceScore: 1.0, slope: nil, confidence: 1.0)
        }

        let terminal = sequence[M - 1].value

        // STATIC: all observations carry the same value.
        if sequence.allSatisfy({ $0.value == terminal }) {
            return DeltaAnalysis(deltaType: .static, terminalValue: terminal,
                                 convergenceScore: 1.0, slope: nil, confidence: 1.0)
        }

        // OSCILLATING: period-2 detected on the last 4 observations (A B A B pattern).
        // Requires at least 4 observations to avoid false positives on short sequences.
        if M >= 4 {
            let tail = sequence.suffix(4).map { $0.value }
            if tail[0] == tail[2] && tail[1] == tail[3] && tail[0] != tail[1] {
                return DeltaAnalysis(deltaType: .oscillating, terminalValue: terminal,
                                     convergenceScore: 0.0, slope: nil, confidence: 0.0)
            }
        }

        // Convergence score C = k/M where k is the count of consecutive trailing
        // observations equal to the terminal value.
        var k = 0
        for obs in sequence.reversed() {
            if obs.value == terminal { k += 1 } else { break }
        }
        let C = Float32(k) / Float32(M)

        if C >= decayLambda {
            return DeltaAnalysis(deltaType: .convergent, terminalValue: terminal,
                                 convergenceScore: C, slope: nil, confidence: C)
        }

        return DeltaAnalysis(deltaType: .divergent, terminalValue: terminal,
                             convergenceScore: C, slope: nil, confidence: 0.0)
    }
}
