//! The distilled-savings factory and its display builder.

use super::format_thousands::format_thousands;
use super::{DistilledSavings, DistilledSkim, ESTIMATOR_NAME};

// MARK: - Display builder

/// Build the display string from the computed savings fields.
///
/// Grammar, by case:
///
///   skim absent, saved_tokens >= 0:
///     `🌱 Distilled: ~R tokens returned vs ~O original · ~S saved (P%)`
///
///   skim absent, saved_tokens < 0 (payload grew):
///     `🌱 Distilled: ~R tokens returned vs ~O original · ~|S| increase (|P|%)`
///
///   skim present, saved_tokens >= 0:
///     `🌱 Distillation saved ~S tokens; skim omitted another ~K tokens.`
///
///   skim present, saved_tokens < 0:
///     `🌱 Distillation added ~|S| tokens; skim omitted ~K tokens.`
///
/// `~` marks estimated values. `·` is U+00B7 with one space each side.
/// `🌱` (U+1F331) is followed by one space.
fn build_display(
    returned_tokens: i64,
    original_tokens: i64,
    saved_tokens: i64,
    saved_percent: i64,
    skim: &Option<DistilledSkim>,
) -> String {
    let p = "~";
    // U+00B7 MIDDLE DOT with one space on each side.
    let dot = " \u{00B7} ";
    // U+1F331 SEEDLING followed by one space.
    let leaf = "\u{1F331} ";

    if let Some(s) = skim {
        // Skim-present forms end with a period.
        let omitted = format_thousands(s.omitted_tokens);
        if saved_tokens >= 0 {
            let saved = format_thousands(saved_tokens);
            format!("{leaf}Distillation saved {p}{saved} tokens; skim omitted another {p}{omitted} tokens.")
        } else {
            let added = format_thousands(-saved_tokens);
            format!("{leaf}Distillation added {p}{added} tokens; skim omitted {p}{omitted} tokens.")
        }
    } else {
        // No-skim forms carry no trailing period.
        let ret = format_thousands(returned_tokens);
        let orig = format_thousands(original_tokens);
        // Use absolute value of percent for the display (sign is in saved/increase wording).
        let pct = saved_percent.unsigned_abs();
        if saved_tokens >= 0 {
            let saved = format_thousands(saved_tokens);
            format!("{leaf}Distilled: {p}{ret} tokens returned vs {p}{orig} original{dot}{p}{saved} saved ({pct}%)")
        } else {
            let added = format_thousands(-saved_tokens);
            format!("{leaf}Distilled: {p}{ret} tokens returned vs {p}{orig} original{dot}{p}{added} increase ({pct}%)")
        }
    }
}

// MARK: - Factory

/// Compute distilled savings from raw token sums.
///
/// Arithmetic is integer-only: no f64, no unguarded narrowing.
///
/// - `original_tokens`: sum of per-match `original_token_count` over the
///   emitted rows that carry a distilled body.
/// - `distilled_tokens`: sum of per-match `token_count` over the same rows.
/// - `skim_omitted_tokens`: tokens removed by skim; `None` when skim not applied.
pub fn measure_distilled_savings(
    original_tokens: i64,
    distilled_tokens: i64,
    skim_omitted_tokens: Option<i64>,
) -> DistilledSavings {
    let omitted = skim_omitted_tokens.unwrap_or(0);
    let returned = distilled_tokens - omitted;
    let saved = original_tokens - distilled_tokens;

    // Integer-only rounding: half-away-from-zero of (saved * 100 / original).
    // Rust's i64 division truncates toward zero, so we add half the
    // denominator before dividing. Positive and negative paths are handled
    // separately so the bias is always away from zero.
    let percent = if original_tokens == 0 {
        0
    } else {
        let scaled = saved * 100;
        let half = original_tokens / 2;
        if saved >= 0 {
            (scaled + half) / original_tokens
        } else {
            -((-scaled + half) / original_tokens)
        }
    };

    let skim_struct = skim_omitted_tokens.map(|o| DistilledSkim { omitted_tokens: o });
    let display = build_display(returned, original_tokens, saved, percent, &skim_struct);

    DistilledSavings {
        returned_tokens: returned,
        original_tokens,
        saved_tokens: saved,
        saved_percent: percent,
        estimated: true,
        estimator: ESTIMATOR_NAME.to_string(),
        skim: skim_struct,
        display,
    }
}
