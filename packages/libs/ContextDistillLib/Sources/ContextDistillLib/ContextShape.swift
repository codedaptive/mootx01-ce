// ContextShape.swift
// Port of record_shape_classifier.py: classify_record (ContextShape+Classify.swift) and its
// hand-written scanners (matchTagLine, matchDateLead, matchBulletLead, matchHeadingLead,
// splitByPipe, countDateAny, countNumberAny, countEmail and shapeScannerHelpers.swift).
//
// Design rules:
//   - No regex engine (no NSRegularExpression, no Swift Regex). Each Python `re`
//     pattern is a hand-written Unicode-scalar scanner.
//   - Index unit: unicodeScalars (Python str uses code points). String.count
//     (grapheme clusters) is never used for length.
//   - Integer division truncates toward zero; for non-negative operands this equals Python's `//`.
//   - Label ranking breaks score ties alphabetically, as Python's tuple sort does.
//   - No Date(), no randomness. Pure functions.

import Foundation

// MARK: - Public API

/// Entry point for structural topology classification.
///
/// All methods are pure functions.  No shared state, no Date(), no randomness.
public enum ContextShape {

    // MARK: nuextract_method_order

    /// Ranks same-model NuExtract templates from structural evidence.
    ///
    /// Mirrors `nuextract_method_order(decision)` in distill_plus_converter.py.
    /// Marked harness-facing; not used in the classification oracle itself.
    public static func nuextractMethodOrder(_ decision: ShapeDecision) -> [String] {
        if decision.has("timeline") {
            return ["timeline", "documentary", "conversation", "compact"]
        }
        // Documentary evidence wins hybrid records with outlines/timelines;
        // the conversation template remains the deterministic second attempt.
        let documentaryScore = max(
            decision.scores["timeline", default: 0],
            decision.scores["outline", default: 0],
            decision.scores["entity_dense", default: 0],
            decision.scores["prose", default: 0]
        )
        let dialogueScore = decision.scores["dialogue", default: 0]
        let firstTwo = dialogueScore > documentaryScore
            ? ["conversation", "documentary"]
            : ["documentary", "conversation"]
        // The compact scalar template is a final same-model method for short or
        // thin documents; policy may omit it for long inputs.
        return firstTwo + ["compact"]
    }

    // MARK: qwen3_method_order

    /// Ranks same-model Qwen3 framings from structural evidence.
    ///
    /// Mirrors `qwen3_method_order(decision)` in distill_plus_converter.py.
    /// Marked harness-facing; not used in the classification oracle itself.
    public static func qwen3MethodOrder(_ decision: ShapeDecision) -> [String] {
        let repetitive = ["dialogue", "timeline", "outline", "hybrid"].contains { decision.has($0) }
        let firstTwo = repetitive ? ["reframed", "standard"] : ["standard", "reframed"]
        if decision.has("dialogue") &&
           decision.scores["dialogue", default: 0] > decision.scores["outline", default: 0] {
            return [firstTwo[0], "dialogue_facts", firstTwo[1], "json_chunks"]
        }
        return firstTwo + ["json_chunks"]
    }
}
