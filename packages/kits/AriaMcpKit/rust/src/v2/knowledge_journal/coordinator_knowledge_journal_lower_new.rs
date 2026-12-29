//! `impl CoordinatorKnowledgeJournalLower`: the constructor.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

use super::CoordinatorKnowledgeJournalLower;

impl CoordinatorKnowledgeJournalLower{pub fn new(coordinator:Arc<Mutex<EstateCoordinator>>)->Self{Self{coordinator}}}
