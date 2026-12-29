import Foundation
import GeniusLocusKit

extension DistilledSavings {

    // MARK: - Factory

    /// Compute savings from raw token sums and build the display string.
    ///
    /// - Parameters:
    ///   - originalTokens: sum of per-match `originalTokenCount` over the
    ///     emitted rows that carry a distilled body.
    ///   - distilledTokens: sum of per-match `tokenCount` (distilled text
    ///     estimate) over the same rows.
    ///   - skimOmittedTokens: tokens removed by skim after distillation.
    ///     Pass `nil` when skim is not applied (the current surface default).
    public static func measure(
        originalTokens: Int64,
        distilledTokens: Int64,
        skimOmittedTokens: Int64?
    ) -> DistilledSavings {
        let omitted = skimOmittedTokens ?? 0
        let returned = distilledTokens - omitted
        let saved = originalTokens - distilledTokens

        // Integer-only rounding, half away from zero. Int64 division truncates toward
        // zero, so half the denominator is added before dividing. Negative values take
        // a separate path so the bias stays away from zero. No Double arithmetic, so
        // there is no precision loss and no unguarded narrowing.
        let percent: Int64
        if originalTokens == 0 {
            percent = 0
        } else {
            let scaled = saved * 100
            let half = originalTokens / 2
            if saved >= 0 {
                percent = (scaled + half) / originalTokens
            } else {
                percent = -((-scaled + half) / originalTokens)
            }
        }

        let skimStruct = skimOmittedTokens.map { DistilledSkim(omittedTokens: $0) }
        let d = buildDisplay(
            returnedTokens: returned,
            originalTokens: originalTokens,
            savedTokens: saved,
            savedPercent: percent,
            skimStruct: skimStruct)

        return DistilledSavings(
            returnedTokens: returned,
            originalTokens: originalTokens,
            savedTokens: saved,
            savedPercent: percent,
            estimated: true,
            estimator: estimatorName,
            skim: skimStruct,
            display: d)
    }
}

// MARK: - Display helpers

/// Format a non-negative `Int64` with comma separators every three digits.
///
/// Implemented by hand: no NumberFormatter, no locale dependency.
/// The caller passes a non-negative value. `buildDisplay` handles the sign.
/// Examples: 0 -> "0", 800 -> "800", 1200 -> "1,200", 1234567 -> "1,234,567".
private func formatThousands(_ n: Int64) -> String {
    let digits = Array(String(n))
    var result = ""
    for (i, c) in digits.reversed().enumerated() {
        if i > 0 && i % 3 == 0 { result = "," + result }
        result = String(c) + result
    }
    return result
}

/// Build the display string from the computed savings fields.
///
/// Grammar (exact bytes):
///
///   skim absent, savedTokens >= 0:
///     `🌱 Distilled: ~R tokens returned vs ~O original · ~S saved (P%)`
///
///   skim absent, savedTokens < 0 (payload grew):
///     `🌱 Distilled: ~R tokens returned vs ~O original · ~|S| increase (|P|%)`
///
///   skim present, savedTokens >= 0:
///     `🌱 Distillation saved ~S tokens; skim omitted another ~K tokens.`
///
///   skim present, savedTokens < 0:
///     `🌱 Distillation added ~|S| tokens; skim omitted ~K tokens.`
///
/// `~` marks estimated values (always applied here). `·` is U+00B7 with
/// one space on each side. `🌱` (U+1F331) is followed by one space.
/// The no-skim forms end without a period; the skim forms end with one.
private func buildDisplay(
    returnedTokens: Int64,
    originalTokens: Int64,
    savedTokens: Int64,
    savedPercent: Int64,
    skimStruct: DistilledSkim?
) -> String {
    let p = "~"
    let dot = " \u{00B7} "
    let leaf = "\u{1F331} "

    if let s = skimStruct {
        let omitted = formatThousands(s.omittedTokens)
        if savedTokens >= 0 {
            let saved = formatThousands(savedTokens)
            return "\(leaf)Distillation saved \(p)\(saved) tokens; skim omitted another \(p)\(omitted) tokens."
        } else {
            let added = formatThousands(-savedTokens)
            return "\(leaf)Distillation added \(p)\(added) tokens; skim omitted \(p)\(omitted) tokens."
        }
    } else {
        let ret = formatThousands(returnedTokens)
        let orig = formatThousands(originalTokens)
        let pct = abs(savedPercent)
        if savedTokens >= 0 {
            let saved = formatThousands(savedTokens)
            return "\(leaf)Distilled: \(p)\(ret) tokens returned vs \(p)\(orig) original\(dot)\(p)\(saved) saved (\(pct)%)"
        } else {
            let added = formatThousands(-savedTokens)
            return "\(leaf)Distilled: \(p)\(ret) tokens returned vs \(p)\(orig) original\(dot)\(p)\(added) increase (\(pct)%)"
        }
    }
}
