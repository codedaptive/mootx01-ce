// packager/glk_response_level.rs — the response shape the packager selected.

/// Which response shape the packager selected for this result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GLKResponseLevel {
    /// Answer block only; no result rows. Used when confidence is CONFIDENT and
    /// the answer fully covers the query.
    L0AnswerOnly,
    /// Answer block + result rows. Used for CONFIDENT (always mode) or INTERMEDIATE.
    L1Full,
    /// Dense rows only; no answer block. Used when WEAK or mode is `Never`.
    RowsOnly,
}
