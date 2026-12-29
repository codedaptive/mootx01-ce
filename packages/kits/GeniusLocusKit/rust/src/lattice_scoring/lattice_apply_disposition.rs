// lattice_scoring/lattice_apply_disposition.rs — LatticeApplyDisposition, what became of one apply.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LatticeApplyDisposition { Applied, Stale, Refused }
