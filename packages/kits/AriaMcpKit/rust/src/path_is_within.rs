use std::path::Path;

/// Lexical component-wise containment; equality counts as within.
/// Callers MUST pass `canonicalize()` output for both arguments: raw
/// `/x/vault/../evil` otherwise reads as within `/x/vault`.
pub(crate) fn path_is_within(root: &Path, candidate: &Path) -> bool {
    candidate.starts_with(root)
}
