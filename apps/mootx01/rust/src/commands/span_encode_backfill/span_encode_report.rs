//! commands/span_encode_backfill/span_encode_report.rs — what the backfill did.

/// What the backfill did.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SpanEncodeReport {
    /// `encoder_models` has no active row: lexical-only estate.
    NoActiveModel,
    /// An active row exists but the encoder could not be built (directory,
    /// vocab hash, or load); the reason is the one line the caller prints.
    ModelUnavailable(String),
    /// Drawers and span rows written, and how many drawers still owe spans.
    Encoded {
        drawers: usize,
        spans: usize,
        remaining: usize,
    },
}
