//! `SelectorKind`: the selector a package manifest's `architecture` names.

/// The standalone Arctic selector or the finder router.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum SelectorKind {
    Arctic,
    Finders,
}
