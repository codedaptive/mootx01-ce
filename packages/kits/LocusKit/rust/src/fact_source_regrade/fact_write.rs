/// What [`write`](super::write) did to one fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FactWrite { Unchanged, Regraded, Demoted }
