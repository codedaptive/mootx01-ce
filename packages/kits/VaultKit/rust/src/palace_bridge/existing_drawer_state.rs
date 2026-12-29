use std::collections::{HashMap, HashSet};

use genius_locus_kit::handle::EstateHandle;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use uuid::Uuid;

use super::PalaceBridge;
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;

type ExistingDrawerState = (
    HashSet<Uuid>,
    HashSet<String>,
    HashMap<Uuid, String>,
    HashMap<Uuid, String>,
);

impl PalaceBridge {

    pub(super) fn existing_drawer_state(
        &self,
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<ExistingDrawerState, VaultKitError> {
        let frame = RecallFrame {
            filter_chain: vec![Filter::Unconfirmed],
            hydration_level: HydrationLevel::Full,
            limit: Some(10_000_000),
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        };
        let drawers = coordinator
            .recall(handle, frame, now)
            .map_err(verb_dispatch_failure)?;
        let node_names = crate::drawer_mapping::resolve_drawer_node_names(
            coordinator,
            handle,
            &drawers,
        );

        let mut lineage_ids = HashSet::new();
        let mut wings = HashSet::new();
        let mut content_by_lineage: HashMap<Uuid, String> = HashMap::new();
        let mut drawer_id_by_lineage: HashMap<Uuid, String> = HashMap::new();
        for d in drawers {
            lineage_ids.insert(d.lineage_id);
            if let Some((wing, _)) = node_names.get(&d.parent_node_id) {
                wings.insert(wing.clone());
            }
            content_by_lineage.entry(d.lineage_id).or_insert(d.content);
            drawer_id_by_lineage.entry(d.lineage_id).or_insert(d.id);
        }
        Ok((lineage_ids, wings, content_by_lineage, drawer_id_by_lineage))
    }
}
