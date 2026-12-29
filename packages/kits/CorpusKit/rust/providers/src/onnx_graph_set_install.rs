//! `OnnxGraphSet::install`.

use std::sync::{Arc, Mutex};

use super::{GraphState, Loaded, OnnxGraphSet};

impl OnnxGraphSet {
    /// `loaded` replaces the providers, the placement and every session (the
    /// probe shape's session is `loaded`'s), and the generation moves on.
    pub(super) fn install(&self, state: &mut GraphState, loaded: Loaded) {
        state.list = Some(loaded.list);
        state.placement = loaded.placement;
        state.sessions.clear();
        state.sessions.insert(self.ladder.smallest(), Arc::new(Mutex::new(loaded.session)));
        state.generation += 1;
    }
}
