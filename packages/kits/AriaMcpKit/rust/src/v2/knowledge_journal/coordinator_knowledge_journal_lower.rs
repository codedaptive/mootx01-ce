//! `CoordinatorKnowledgeJournalLower`: the lower over an estate coordinator.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

pub struct CoordinatorKnowledgeJournalLower{pub(super) coordinator:Arc<Mutex<EstateCoordinator>>}
