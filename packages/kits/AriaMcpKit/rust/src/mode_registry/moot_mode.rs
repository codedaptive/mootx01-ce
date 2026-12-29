//! `MootMode`: the five advisory mode names.

/// The five advisory mode names.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MootMode {
    Recall,
    Filing,
    Lenses,
    Vault,
    Curator,
}
