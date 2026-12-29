//! The constructor of `CoordinatorMemoryMutationLower`.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

use super::CoordinatorMemoryMutationLower;

impl CoordinatorMemoryMutationLower { pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>) -> Self { Self { coordinator } } }
