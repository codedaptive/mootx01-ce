//! `FactPassPage`: which walk of the fact pass a page belonged to.

/// Which walk of `run_fact_vector_pass` a page belonged to, handed to its
/// `between_pages` callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FactPassPage {
    /// A page of the retired-holder sweep.
    Sweep,
    /// A page of the owed-fact encode.
    Encode,
}
