use super::normalize_date::normalize_date;
use super::normalize_text::normalize_text;
use super::CanonicalTemporalPrecision;

// Inspect explicit calendar precision without altering stored source text.
pub(crate) fn explicit_date_precision(text: &str) -> Option<CanonicalTemporalPrecision> {
    normalize_date(&normalize_text(text)).map(|value| value.precision)
}
