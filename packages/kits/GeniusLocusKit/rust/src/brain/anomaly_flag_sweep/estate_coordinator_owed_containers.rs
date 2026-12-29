use std::collections::{BTreeMap, BTreeSet};
use engram_lib::chest_placement;
use queuekit::HLC;
use super::roster_rows::{cursor_id, failure, mark_container_dirty, stamp, stream, Cursor, RosterRow, AUDIT_FOLD};
use super::{containers_of, AnomalyContainer};
use crate::{coordinator::{EstateCoordinator, GeniusLocusKitError}, handle::EstateHandle};

impl EstateCoordinator {
    pub fn anomaly_sweep_owed_containers(
        &self,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<Option<Vec<AnomalyContainer>>, GeniusLocusKitError> {
        let estate = self.estate_for_verb(handle).map_err(failure)?;
        let checkpoints = self.fact_checkpoints(handle)?;
        let stream = stream();
        let note_owed = |container: &AnomalyContainer| self.owe_anomaly_sweep_container(handle, container);

        let listed_already = self.anomaly_sweep_owed.borrow().get(handle).map(|o| o.listed).unwrap_or(false);
        let known: Option<BTreeMap<String, bool>> = if listed_already {
            None
        } else {
            let mut rows = BTreeMap::new();
            for payload in checkpoints.payloads(&stream).map_err(failure)? {
                if let Ok(row) = serde_json::from_slice::<RosterRow>(&payload) {
                    rows.insert(row.container, row.dirty);
                }
            }
            Some(rows)
        };
        let mut cursor_data = checkpoints.read(&cursor_id(), &stream).map_err(failure)?;
        if cursor_data.is_none() && known.as_ref().is_some_and(|rows| rows.values().all(|dirty| *dirty)) {
            let head = serde_json::to_vec(&Cursor { physical_time: now - 1, logical_count: i32::MAX, node_id: i32::MAX })
                .map_err(failure)?;
            if checkpoints.compare_and_swap(&cursor_id(), &stream, None, &head, stamp(now)).map_err(failure)? {
                cursor_data = Some(head);
            } else {
                cursor_data = checkpoints.read(&cursor_id(), &stream).map_err(failure)?;
            }
        }
        let mut after: Option<HLC> = match &cursor_data {
            Some(data) => {
                let c: Cursor = serde_json::from_slice(data).map_err(failure)?;
                Some(HLC { physical_time: c.physical_time, logical_count: c.logical_count, node_id: c.node_id })
            }
            None => None,
        };
        let mut folds = 0;
        while folds < 8 {
            let events = estate.audit_events(after, AUDIT_FOLD).map_err(failure)?;
            let Some(last) = events.last() else { break };
            let mut ids: BTreeSet<String> = BTreeSet::new();
            for event in &events {
                ids.extend(locus_kit::id_binding::id_spellings(&uuid::Uuid::from_u128(event.row_id.0)));
            }
            let id_refs: Vec<&str> = ids.iter().map(String::as_str).collect();
            let drawers = estate.get_drawers(&id_refs).map_err(failure)?;
            let parents: Vec<String> = drawers.iter().map(|d| d.parent_node_id.clone()).collect::<BTreeSet<_>>().into_iter().collect();
            let names = estate.resolve_drawer_node_names(&parents).unwrap_or_default();
            let mut page_owed = Vec::new();
            for parent in &parents {
                if self.duty_count_gives_way() { return Ok(None); }
                let Some((wing, room)) = names.get(parent) else { continue };
                let container = AnomalyContainer { node_id: parent.clone(), wing: wing.clone(), room: room.clone() };
                mark_container_dirty(&checkpoints, &container, now)?;
                let count = estate.live_drawer_count(parent).map_err(failure)?;
                if count < chest_placement::CAPACITY {
                    page_owed.push(container);
                }
            }
            let drawer_ids: BTreeSet<String> = drawers.iter().map(|d| d.id.to_lowercase()).collect();
            for event in &events {
                if event.verb != locus_kit::estate_verbs::CHEST_REBIN_VERB {
                    continue;
                }
                let room_id = uuid::Uuid::from_u128(event.row_id.0).hyphenated().to_string();
                if drawer_ids.contains(&room_id) {
                    continue;
                }
                let names = estate.resolve_drawer_node_names(std::slice::from_ref(&room_id)).unwrap_or_default();
                let Some((wing, room)) = names.get(&room_id) else { continue };
                self.anomaly_sweep_room_listings.set(self.anomaly_sweep_room_listings.get() + 1);
                for (container, count) in containers_of(estate, wing, room).map_err(failure)? {
                    if self.duty_count_gives_way() { return Ok(None); }
                    mark_container_dirty(&checkpoints, &container, now)?;
                    if count < chest_placement::CAPACITY {
                        page_owed.push(container);
                    }
                }
            }
            page_owed.iter().for_each(note_owed);
            let next = serde_json::to_vec(&Cursor {
                physical_time: last.hlc.physical_time,
                logical_count: last.hlc.logical_count,
                node_id: last.hlc.node_id,
            })
            .map_err(failure)?;
            checkpoints
                .compare_and_swap(&cursor_id(), &stream, cursor_data.as_deref(), &next, stamp(now))
                .map_err(failure)?;
            after = Some(last.hlc);
            cursor_data = Some(next);
            folds += 1;
            if events.len() < AUDIT_FOLD {
                break;
            }
        }

        if let Some(known) = known {
            let mut listed = Vec::new();
            for entry in estate.room_level_fingerprints().map_err(failure)? {
                if self.duty_count_gives_way() {
                    return Ok(None);
                }
                self.anomaly_sweep_room_listings.set(self.anomaly_sweep_room_listings.get() + 1);
                for (container, count) in containers_of(estate, &entry.wing, &entry.room).map_err(failure)? {
                    if count < chest_placement::CAPACITY && *known.get(&container.node_id.to_lowercase()).unwrap_or(&true) {
                        listed.push(container);
                    }
                }
            }
            listed.iter().for_each(note_owed);
            self.anomaly_sweep_owed.borrow_mut().entry(*handle).or_default().listed = true;
        }
        Ok(Some(self.anomaly_sweep_owed.borrow().get(handle).map(|o| o.containers()).unwrap_or_default()))
    }
}
