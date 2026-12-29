// brain/anomaly_flag_sweep/anomaly_sweep_owed.rs — the retained owed set of
// one open estate.

use std::collections::HashMap;

use super::AnomalyContainer;

/// The owed set of one open estate, kept between batches so a debt read
/// never lists the tree twice per open. Insertion order is the scoring
/// order; a container is held once, keyed by its lowercased node id.
#[derive(Default)]
pub struct AnomalySweepOwed {
    /// Whether the tree has been walked once for this open.
    pub(super) listed: bool,
    order: Vec<String>,
    by_id: HashMap<String, AnomalyContainer>,
}

impl AnomalySweepOwed {
    pub(super) fn insert(&mut self, container: &AnomalyContainer) {
        let key = container.node_id.to_lowercase();
        if self.by_id.insert(key.clone(), container.clone()).is_none() {
            self.order.push(key);
        }
    }

    pub(super) fn remove(&mut self, container: &AnomalyContainer) {
        let key = container.node_id.to_lowercase();
        if self.by_id.remove(&key).is_some() {
            self.order.retain(|k| k != &key);
        }
    }

    pub(super) fn containers(&self) -> Vec<AnomalyContainer> {
        self.order.iter().filter_map(|k| self.by_id.get(k).cloned()).collect()
    }
}
