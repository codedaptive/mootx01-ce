//! `LatticeReceiverProfile`: a lattice catalog and policy the receiver accepts.

use crate::lattice_suggestion_adapter::LatticeScorePolicy;
use lattice_lib::lattice_scoring::LatticeLabelCatalog;

#[derive(Clone)]
pub struct LatticeReceiverProfile { pub catalog: LatticeLabelCatalog, pub policy: LatticeScorePolicy }
