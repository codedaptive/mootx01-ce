// GLKResultsPackager+package.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

extension GLKResultsPackager {
    /// Package a recall result into the response shape demanded by `mode`.
    ///
    /// - Parameters:
    ///   - result: The `GLKRecallResult` from `GeniusLocusKit.recall(_:_:now:)`.
    ///   - mode: The caller-requested answer mode (never/always/auto).
    ///   - composedAnswer: Pre-composed answer text from the synthesis path.
    ///     Required when `mode != .never`. Nil for mode == .never.
    ///   - thresholds: Gate thresholds read from the recall_tuning manifest.
    ///     Use `PackagerThresholds.default` when no manifest is provisioned.
    /// - Returns: A `GLKPackagedResult` ready for serialization.
    public func package(
        result: GLKRecallResult,
        mode: PackagerAnswerMode,
        composedAnswer: String?,
        thresholds: PackagerThresholds = .default
    ) -> GLKPackagedResult {
        // Fast path: answer:never bypasses all gate computation.
        // The cliff cutoff is NOT applied in never mode.
        if mode == .never {
            return GLKPackagedResult(
                level: .rowsOnly,
                answerBlock: nil,
                rows: result.hits,
                totalCount: result.hits.count
            )
        }

        let signals = computeSignals(
            result: result,
            composedAnswer: composedAnswer,
            thresholds: thresholds
        )

        let confidence = classifyConfidence(signals: signals, thresholds: thresholds)

        let cutoffRows = cliffCutoff(hits: result.hits, thresholds: thresholds)

        let citationIDs = Array(result.hits.prefix(5).compactMap { $0.drawer?.id })

        // Build the answer block when the confidence gate passes (not WEAK)
        // and a composed answer text is available.
        let answerBlock: GLKAnswerBlock? = {
            guard confidence != .weak, let text = composedAnswer, !text.isEmpty else {
                return nil
            }
            // Map internal confidence to the two public levels (spec §5: WEAK
            // carries no block so only confident/intermediate appear here).
            let blockConfidence: PackagerConfidenceLevel =
                confidence == .confident ? .confident : .intermediate
            return GLKAnswerBlock(
                text: text,
                citationIDs: citationIDs,
                confidence: blockConfidence,
                signals: signals
            )
        }()

        let level: GLKResponseLevel
        let rows: [RecallHit]
        switch mode {
        case .never:
            // Unreachable: handled by the fast path above.
            level = .rowsOnly
            rows = result.hits
        case .always:
            // Always L1: answer block (if confidence >= INTERMEDIATE) + rows.
            // If answer is unavailable (nil), emit rowsOnly.
            if answerBlock != nil {
                level = .l1Full
                rows = cutoffRows
            } else {
                level = .rowsOnly
                rows = cutoffRows
            }
        case .auto:
            switch confidence {
            case .confident:
                // CONFIDENT → L0: answer only, no rows. result_count is in
                // the block so the caller knows rows exist server-side.
                level = answerBlock != nil ? .l0AnswerOnly : .rowsOnly
                rows = []
            case .intermediate:
                // INTERMEDIATE → L1: answer + rows.
                level = answerBlock != nil ? .l1Full : .rowsOnly
                rows = cutoffRows
            case .weak:
                // WEAK → rowsOnly: do not compose a probably-wrong answer.
                level = .rowsOnly
                rows = cutoffRows
            }
        }

        return GLKPackagedResult(
            level: level,
            answerBlock: answerBlock,
            rows: rows,
            totalCount: result.hits.count
        )
    }
}
