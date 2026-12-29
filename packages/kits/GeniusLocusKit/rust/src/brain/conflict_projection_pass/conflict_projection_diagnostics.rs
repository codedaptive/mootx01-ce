// brain/conflict_projection_pass/conflict_projection_diagnostics.rs — why
// scanned facts did not become signatures, counted per pass.

/// Why a scanned KGFact did not become a ConflictSignature. Counted per
/// pass and surfaced through the report's `coverage: <projected>/<scanned>`
/// and `unknown_or_invalid: N` lines (M0 §7) — never silently dropped.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConflictProjectionDiagnostics {
    /// Facts examined this pass.
    pub scanned: usize,
    /// Facts that produced a signature.
    pub projected: usize,
    /// Facts whose adjective state is not Active (withdrawn, rejected,
    /// superseded, tombstoned, pending, contested). Excluded before
    /// evaluation per M0 §1 — only active standing can prove.
    pub inactive: usize,
    /// Facts whose predicate resolves to no registered dimension. These
    /// stay in the lexical hunter's domain (UnknownRule never proves);
    /// they are NOT signatures.
    pub unregistered: usize,
    /// Facts on a registered dimension whose object failed the rule's
    /// normalizer (ambiguous date, out-of-set enum token, malformed
    /// number). The typed lane refuses to guess: these count toward the
    /// report's `unknown_or_invalid` line.
    pub unparsed: usize,
}
