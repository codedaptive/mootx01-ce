// `select_kind`: the first kind in a priority list that is available and admitted.

use super::*;

/// Walks `priority` in order and returns the first kind for which both
/// `is_available` and `is_admitted` hold. Returns `KernelKind::Scalar` when no
/// entry survives, so the result is always a kind this port can construct.
///
/// Both predicates are parameters so the selection logic can be exercised
/// with injected host sets in `mod tests`. Production passes `is_available`
/// and `is_admitted`.
pub(crate) fn select_kind(
    priority: &[KernelKind],
    is_available: impl Fn(KernelKind) -> bool,
    is_admitted: impl Fn(KernelKind) -> bool,
) -> KernelKind {
    priority
        .iter()
        .copied()
        .find(|&kind| is_available(kind) && is_admitted(kind))
        .unwrap_or(KernelKind::Scalar)
}
