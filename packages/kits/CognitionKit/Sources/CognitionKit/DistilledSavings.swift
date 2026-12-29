// DistilledSavings.swift
//
// Structured metadata reporting how much context the distilled payload
// saved against the original bodies of the same returned records.
//
// `DistilledSavings` is produced by the ARIA v2 surface for
// `moot_recall_distilled`, from the per-match `tokenCount` and
// `originalTokenCount` the `distilled_recall` recipe carries, summed over
// the rows the surface emits (after its row cap and privacy projection). It
// compares the distilled payload cost (tokens sent to the caller) against the
// original body cost (what naive full-body hydration would pay). Estimates are
// labelled, and the estimator is named for provenance.
//
// `skim` is set only when the caller supplies skim-omitted tokens to
// `DistilledSavings.measure`. `moot_recall_distilled` supplies none, so its
// output carries no skim.
//
// Codable: synthesised. Key names equal Swift property names (camelCase).
// The `skim` key is absent from encoded output when `skim == nil`, because
// synthesised `Codable` uses `encodeIfPresent` for optional properties.
//
// Bitmap rule: `estimated` is a plain `Bool` stored property on a pure value
// type that is never persisted to an estate. The rule covers persisted entity
// types only.

import Foundation
import GeniusLocusKit

// MARK: - DistilledSavings

/// Tokens the distilled payload saved against the original bodies of
/// the same returned records.
///
/// ## Arithmetic
///
/// `measure(originalTokens:distilledTokens:skimOmittedTokens:)` computes:
///
///   - `returnedTokens = distilledTokens - (skimOmittedTokens ?? 0)`:
///     tokens actually sent to the caller after skim.
///   - `savedTokens = originalTokens - distilledTokens`: saving from
///     distillation alone; negative when the payload grew.
///   - `savedPercent`: `savedTokens * 100 / originalTokens` rounded
///     half-away-from-zero using integer arithmetic only (no Double,
///     no unguarded narrowing). Zero when `originalTokens == 0`.
///
/// ## Growth is reported as a positive increase
///
/// When `savedTokens < 0` the display says "increase" and uses the
/// absolute value. `savedTokens` itself is signed so the raw number
/// is always recoverable.
///
/// ## Codable
///
/// Keys are camelCase Swift property names (synthesised). The `skim` key
/// is absent from encoded output when `skim == nil`. Decoders may omit the
/// `skim` key and get `nil`.
public struct DistilledSavings: Sendable, Equatable, Codable {
    /// One opt-in boundary for text-pair accounting and the caller-facing line.
    /// Pass only authorized, actually returned bodies. `skimmed` is the final
    /// preview, not its fullText/continuation. Disabled calls do no counting.
    public static func text(
        original: String, reduced: String, enabled: Bool,
        skimmed: String? = nil
    ) -> String {
        guard enabled else { return "" }
        let originalCount = GeniusLocusKit.estimatedTokenCount(of: original)
        let reducedCount = GeniusLocusKit.estimatedTokenCount(of: reduced)
        let omitted = skimmed.map {
            reducedCount - GeniusLocusKit.estimatedTokenCount(of: $0)
        }
        // A longer preview is not an omission. Report the final text as a direct
        // reduction or growth, not as negative skim savings.
        if let omitted, omitted < 0, let skimmed {
            return measure(originalTokens: originalCount,
                           distilledTokens: GeniusLocusKit.estimatedTokenCount(of: skimmed),
                           skimOmittedTokens: nil).display
        }
        return measure(originalTokens: originalCount, distilledTokens: reducedCount,
                       skimOmittedTokens: omitted).display
    }

    /// Tokens sent to the caller: `distilledTokens - (skimOmittedTokens ?? 0)`.
    public let returnedTokens: Int64
    /// Sum of `originalTokenCount` over the emitted rows that carry a
    /// distilled body: the cost of naive full-body hydration.
    public let originalTokens: Int64
    /// `originalTokens - distilledTokens`. Negative when the distilled
    /// payload is larger than the original bodies.
    public let savedTokens: Int64
    /// `savedTokens * 100 / originalTokens`, rounded half-away-from-zero.
    /// Negative when the payload grew. Zero when `originalTokens == 0`.
    public let savedPercent: Int64
    /// Always `true`: token counts use `ContextDistillLib.estimateTokens`.
    public let estimated: Bool
    /// Name of the estimator that produced the token counts.
    public let estimator: String
    /// Tokens omitted by skim after distillation. `nil` when skim is not
    /// applied, which is the current `moot_recall_distilled` behaviour.
    public let skim: DistilledSkim?
    /// Human-readable summary of the savings, suitable for logging or
    /// tool-response metadata.
    public let display: String

    /// The estimator used for all token-count estimates in this struct.
    ///
    /// Value is stable across versions; callers may compare against it.
    public static let estimatorName =
        "ContextDistillLib.estimateTokens (TokenCompaction v1)"

    // MARK: - Public memberwise init

    public init(
        returnedTokens: Int64,
        originalTokens: Int64,
        savedTokens: Int64,
        savedPercent: Int64,
        estimated: Bool,
        estimator: String,
        skim: DistilledSkim?,
        display: String
    ) {
        self.returnedTokens = returnedTokens
        self.originalTokens = originalTokens
        self.savedTokens = savedTokens
        self.savedPercent = savedPercent
        self.estimated = estimated
        self.estimator = estimator
        self.skim = skim
        self.display = display
    }
}
