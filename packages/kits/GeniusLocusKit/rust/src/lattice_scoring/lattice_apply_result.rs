// lattice_scoring/lattice_apply_result.rs — LatticeApplyResult, an apply request and its disposition.

use super::{LatticeApplyDisposition, LatticeApplyRequest};

#[derive(Clone, Debug)]
pub struct LatticeApplyResult { pub request: LatticeApplyRequest, pub disposition: LatticeApplyDisposition }
