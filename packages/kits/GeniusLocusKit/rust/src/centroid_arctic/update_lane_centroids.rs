// centroid_arctic/update_lane_centroids.rs — the container-centroid fold: reads the lane and
// member rows a batch reaches, folds it, and commits every change at once.
// Over 150 lines: `update_lane_centroids` is one function whose closures share its local
// state, so it cannot be cut without a logic edit.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use queuekit::{CheckpointPrecondition, JobId, QueueCheckpointWrite};
use substrate_types::hlc::HLC;
use synapsekit::ContainerVectorWrite;
use uuid::Uuid;

use crate::signal_read::{signal_underlying, SignalReadError};
use crate::span_content_version::span_content_version;
use crate::EstateHandle;
use super::centroid_resources::CentroidResources;
use super::checkpoint_keys::{centroid_id, centroid_stream, member_id, member_prefix, member_stream, refresh_id, refresh_stream};
use super::container_checkpoint::ContainerCheckpoint;
use super::lane_centroid_checkpoint::LaneCentroidCheckpoint;
use super::lane_identity::LaneIdentity;
use super::lane_member_row::LaneMemberRow;
use super::{coefficient_identity_bytes, ContainerBuildReport};

/// Member rows a rebuild writes per commit. A rebuild writes them ahead of its
/// lane rows, under incarnations no lane row names yet, so they are inert until
/// the lane commit lands and need not share its transaction.
const REBUILD_MEMBER_COMMIT_SIZE: usize = 4_000;
/// Sources a rebuild folds between two progress reports to the host's
/// `CentroidRebuildProgressObserver`.
const REBUILD_PROGRESS_INTERVAL: usize = 10_000;
/// A scoped LSA basis (`lsa-v1/<wing id>`) cannot contribute outside its own wing: true when the
/// lane's basis names a wing that is not among the drawer's ancestors.
fn lane_outside_scoped_basis(first: &synapsekit::vector_store::CentroidVectorContribution, ancestors: &[locus_kit::node::Node]) -> bool {
    first.model_id.starts_with("lsa-v1/") && !ancestors.iter().any(|node|
        node.depth == 1 && first.model_id == format!("lsa-v1/{}", node.id.to_string().to_lowercase()))
}

impl CentroidResources {
    /// Fold `source_ids` into the container-centroid lanes and publish what changed.
    ///
    /// Reads only the lane rows the batch reaches (by key) and the member rows of the batch's
    /// sources: by key when `keyed`, by source prefix otherwise. A `rebuild` reads every lane row
    /// (in `node_scope` when given) instead and folds from nothing. Every lane row, member row and
    /// legacy Arctic checkpoint the call changes lands in one `QueueCheckpointStore::commit`,
    /// fenced by the bytes each lane row held when read, so a concurrent fold makes this one fail
    /// and the estate owed a rebuild rather than half-applied.
    ///
    /// `keyed` applies to add/replace folds only (`!removing && !rebuild`). See
    /// `fold_freshly_encoded_container_centroid_sources` for when that is exact.
    /// `all_active`: fold every active drawer of the estate, read page by page (`source_ids` is
    /// ignored), failing past the given source bound. A full rebuild only.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn update_lane_centroids(&self, handle: &EstateHandle, source_ids: &[String], removing: bool, rebuild: bool, keyed: bool, now_millis: i64, node_scope: Option<&HashSet<String>>, all_active: Option<usize>) -> Result<ContainerBuildReport, SignalReadError> {
        use std::sync::atomic::Ordering::Relaxed;
        let keyed = keyed && !removing && !rebuild;
        let vectors = self.vectors.clone();
        let estate = &self.estate;
        let nodes = estate.node_store().ok_or_else(|| signal_underlying("no node store"))?;
        let checkpoints = self.checkpoints.clone();
        let stamp = HLC { physical_time: now_millis, logical_count: 0, node_id: 0 };
        let arctic_model = self.arctic_model.clone();
        let mut ids = source_ids.to_vec(); ids.sort(); ids.dedup();
        // Lane rows as read: the bytes fence the commit; the row is `None` for a row this build
        // cannot decode (an older format), which is overwritten.
        let mut previous: BTreeMap<String, (Option<LaneCentroidCheckpoint>, Vec<u8>)> = BTreeMap::new();
        let mut states: BTreeMap<String, LaneCentroidCheckpoint> = BTreeMap::new();
        let mut touched: BTreeSet<String> = BTreeSet::new();
        let mut requested: HashSet<String> = HashSet::new();
        let mut known: HashSet<String> = HashSet::new();
        // Member row id -> its new row, or `None` to delete it.
        let mut member_writes: BTreeMap<String, Option<LaneMemberRow>> = BTreeMap::new();
        let mut owes_rebuild = false;
        let mut serving: HashMap<String, i64> = HashMap::new();
        // Lane keys per (container, space). A key is a digest of its container and space only,
        // and a rebuild asks for it once per (source, ancestor, lane): millions of digests for a
        // few hundred distinct keys.
        let mut lane_keys: HashMap<(Uuid, String), String> = HashMap::new();
        let mut lane_key = |node: &locus_kit::node::Node, space: &str| -> String {
            lane_keys.entry((node.id, space.to_string()))
                .or_insert_with(|| LaneCentroidCheckpoint::key_for(&node.id.to_string().to_lowercase(), space)).clone()
        };
        // Containers as read, `None` for one that does not exist: a drawer's ancestry is a
        // handful of containers every sibling shares.
        let mut node_cache: HashMap<Uuid, Option<locus_kit::node::Node>> = HashMap::new();

        // Load the lane rows not yet asked for; each is asked for once, present or absent.
        let mut load_lanes = |keys: Vec<String>, previous: &mut BTreeMap<String, (Option<LaneCentroidCheckpoint>, Vec<u8>)>,
            states: &mut BTreeMap<String, LaneCentroidCheckpoint>, touched: &mut BTreeSet<String>,
            requested: &mut HashSet<String>, owes_rebuild: &mut bool| -> Result<(), SignalReadError> {
            let fresh: BTreeSet<String> = keys.into_iter().filter(|k| !requested.contains(k)).collect();
            requested.extend(fresh.iter().cloned());
            if fresh.is_empty() { return Ok(()); }
            let wanted: Vec<JobId> = fresh.into_iter().map(JobId).collect();
            for (id, bytes) in checkpoints.payloads_by_id(&centroid_stream(), &wanted).map_err(signal_underlying)? {
                self.rows_read.fetch_add(1, Relaxed); self.bytes_read.fetch_add(bytes.len(), Relaxed);
                let row = serde_json::from_slice::<LaneCentroidCheckpoint>(&bytes).ok();
                previous.insert(id.0.clone(), (row.clone(), bytes));
                let Some(row) = row else { *owes_rebuild = true; continue };
                if row.accumulator.source_count() == 0 { continue; }
                let generation = match serving.get(&row.model_id) {
                    Some(g) => *g,
                    None => { let g = vectors.serving_generation(&row.model_id).map_err(|e| SignalReadError::Underlying(format!("{e:?}")))?; serving.insert(row.model_id.clone(), g); g }
                };
                // A state built on a retired span generation cannot be folded into; it is dropped
                // (retired at publish) and the estate is owed a rebuild.
                if generation != row.generation { touched.insert(id.0); *owes_rebuild = true; } else { states.insert(id.0, row); }
            }
            Ok(())
        };
        // A whole rebuild has no old addends to subtract. Avoid an eager estate-wide span scan.
        let live_inputs = if rebuild { Vec::new() } else { vectors.centroid_contributions(&ids).map_err(|e| SignalReadError::Underlying(format!("{e:?}")))? };
        let mut known_inputs = HashMap::<(String, String), Vec<_>>::new();
        for input in &live_inputs { known_inputs.entry((input.item_id.clone(), input.space_id.clone())).or_default().push(input); }
        // A member row read for a selected source. One that belongs to its lane's live incarnation
        // is subtracted, so the add step re-places the source under its current ancestry and
        // vectors; any other is left over from an earlier incarnation and is deleted.
        let settle = |member_id: String, source_id: &str, lane_key: &str, bytes: &[u8],
            states: &mut BTreeMap<String, LaneCentroidCheckpoint>, touched: &mut BTreeSet<String>,
            known: &mut HashSet<String>, member_writes: &mut BTreeMap<String, Option<LaneMemberRow>>| {
            self.rows_read.fetch_add(1, Relaxed); self.bytes_read.fetch_add(bytes.len(), Relaxed);
            member_writes.insert(member_id, None);
            let Ok(member) = serde_json::from_slice::<LaneMemberRow>(bytes) else { return };
            let Some(state) = states.get_mut(lane_key).filter(|s| s.incarnation == member.incarnation) else { return };
            known.insert(source_id.to_string());
            match known_inputs.get(&(source_id.to_string(), state.accumulator.space_id.clone())) {
                Some(input) => {
                    let dimension = state.accumulator.sum.len();
                    let mut sum = vec![0.0; dimension];
                    for row in input.iter().filter(|r| r.coefficients.len() == dimension) {
                        for (target, value) in sum.iter_mut().zip(&row.coefficients) { *target += value; }
                    }
                    let fingerprint = corpus_kit::content::content_digest_bytes(&coefficient_identity_bytes(input.iter().map(|r| r.coefficients.as_slice())));
                    state.accumulator.remove(source_id, &member.contribution, Some((&sum, input.len(), &fingerprint)));
                }
                None => state.accumulator.remove(source_id, &member.contribution, None),
            }
            if let Some(token) = &member.arctic_token { state.arctic.remove(token); }
            touched.insert(lane_key.to_string());
        };

        if rebuild {
            for bytes in checkpoints.payloads(&centroid_stream()).map_err(signal_underlying)? {
                let Ok(identity) = serde_json::from_slice::<LaneIdentity>(&bytes) else { continue };
                if node_scope.is_some_and(|nodes| !nodes.contains(&identity.node_id)) { continue; }
                self.rows_read.fetch_add(1, Relaxed); self.bytes_read.fetch_add(bytes.len(), Relaxed);
                let key = LaneCentroidCheckpoint::key_for(&identity.node_id, &identity.accumulator.space_id);
                previous.insert(key.clone(), (serde_json::from_slice::<LaneCentroidCheckpoint>(&bytes).ok(), bytes));
                touched.insert(key.clone()); requested.insert(key);
            }
        } else {
            // No lane checkpoint and no refresh token: an estate whose drawers were vectored before
            // it ever built centroids, so a fold of this batch alone cannot be the whole picture.
            // An estate born empty carries the clean token from its first wiring and folds every
            // source keyed from nothing (`note_container_centroids_born_empty`).
            if !checkpoints.has_checkpoint(&centroid_stream(), LaneCentroidCheckpoint::KEY_PREFIX).map_err(signal_underlying)?
                && checkpoints.read(&refresh_id(), &refresh_stream()).map_err(signal_underlying)?.is_none() {
                owes_rebuild = true;
            }
            if !keyed {
                // Every lane each selected source sits in now, by its member rows.
                let mut found = Vec::new();
                for id in &ids {
                    let prefix = member_prefix(id);
                    for (member, bytes) in checkpoints.payloads_with_prefix(&member_stream(), &prefix).map_err(signal_underlying)? {
                        let lane = member.0[prefix.len()..].to_string();
                        found.push((member.0, id.clone(), lane, bytes));
                    }
                }
                load_lanes(found.iter().map(|f| f.2.clone()).collect(), &mut previous, &mut states, &mut touched, &mut requested, &mut owes_rebuild)?;
                for (member, source, lane, bytes) in found {
                    settle(member, &source, &lane, &bytes, &mut states, &mut touched, &mut known, &mut member_writes);
                }
            }
        }
        if removing && ids.iter().any(|id| !known.contains(id)) { owes_rebuild = true; }
        if !removing {
            // A full rebuild's sources: the estate's active drawers, a page at a time, so each
            // drawer is read once and none is held past its page. Its progress total is the drawer
            // row count, an upper bound (tombstoned rows are not read); the last report gives the
            // true one.
            let progress = if all_active.is_some() { self.progress.clone() } else { None };
            let progress_total = if progress.is_some() { estate.count_drawer_rows().map_err(signal_underlying)? } else { 0 };
            let (mut start, mut cursor, mut reported): (usize, Option<String>, usize) = (0, None, 0);
            loop {
                let drawers = match all_active {
                    Some(max_sources) => {
                        let page = estate.active_drawers_after(cursor.as_deref(), 256).map_err(signal_underlying)?;
                        let Some(last) = page.last() else { break };
                        cursor = Some(last.id.clone());
                        if start + page.len() > max_sources { return Err(signal_underlying("centroid source bound exceeded")); }
                        page
                    }
                    None => {
                        if start >= ids.len() { break; }
                        // One indexed read per chunk, in `ids` order.
                        let chunk_ids: Vec<&str> = ids[start..(start + 256).min(ids.len())].iter().map(String::as_str).collect();
                        estate.get_drawers(&chunk_ids).map_err(signal_underlying)?
                    }
                };
                let page_count = if all_active.is_some() { drawers.len() } else { (ids.len() - start).min(256) };
                let mut eligible = Vec::new();
                for row in drawers {
                    let tier = (row.adjective_bitmap >> 6) & 0x3f;
                    if row.tombstoned_at.is_none() && (row.adjective_bitmap & 0x3f) <= 3 && (tier == 0 || tier == 16) { eligible.push(row); }
                }
                // Drawers CorpusKit has tombstoned are not folded in. This is the exclusion
                // container_cohorts applies at query time, so the checkpoint and the cohort agree.
                let page_ids: HashSet<String> = eligible.iter().map(|row| row.id.clone()).collect();
                let removed = self.live.removed_among(&page_ids).map_err(signal_underlying)?;
                eligible.retain(|row| !removed.contains(&row.id));
                let contributions = vectors.centroid_contributions(&eligible.iter().map(|r| r.id.clone()).collect::<Vec<_>>()).map_err(|e| SignalReadError::Underlying(format!("{e:?}")))?;
                // Per drawer: its content version, its lanes (space -> contribution rows) and its live ancestor containers.
                let mut plans = Vec::new();
                // Each drawer's rows, grouped once per page in their read order (filtering the whole
                // page per drawer would be quadratic in the page).
                let mut rows_by_item: HashMap<&str, Vec<&synapsekit::vector_store::CentroidVectorContribution>> = HashMap::new();
                for row in &contributions { rows_by_item.entry(row.item_id.as_str()).or_default().push(row); }
                for drawer in eligible {
                    let cv = span_content_version(&drawer.content);
                    let mut lanes = BTreeMap::<String, Vec<_>>::new();
                    for row in rows_by_item.get(drawer.id.as_str()).into_iter().flatten().copied()
                        .filter(|r| r.content_version.as_ref().map_or(true, |v| *v == cv)) {
                        lanes.entry(row.space_id.clone()).or_default().push(row);
                    }
                    let mut ancestors = Vec::new(); let mut parent = Uuid::parse_str(&drawer.parent_node_id).ok(); let mut seen = HashSet::new();
                    while let Some(id) = parent {
                        if !seen.insert(id) { break; }
                        let node = match node_cache.get(&id) {
                            Some(cached) => cached.clone(),
                            None => { let read = nodes.get_node(id).map_err(signal_underlying)?; node_cache.insert(id, read.clone()); read }
                        };
                        let Some(node) = node else { break; };
                        if node.lifecycle != 0 { break; }
                        parent = node.parent_id;
                        if node.depth > 0 { ancestors.push(node); }
                    }
                    plans.push((drawer, cv, lanes, ancestors));
                }
                // Exactly the (source, lane) pairs the fold loop below writes: each ancestor
                // container x each lane of each selected drawer.
                let mut pairs: Vec<(String, String)> = Vec::new();
                for (drawer, _, lanes, ancestors) in &plans {
                    for (space, lane) in lanes {
                        if lane_outside_scoped_basis(lane[0], ancestors) { continue; }
                        for node in ancestors {
                            if node_scope.is_some_and(|ids| !ids.contains(&node.id.to_string())) { continue; }
                            pairs.push((drawer.id.clone(), lane_key(node, space)));
                        }
                    }
                }
                if !rebuild {
                    load_lanes(pairs.iter().map(|p| p.1.clone()).collect(), &mut previous, &mut states, &mut touched, &mut requested, &mut owes_rebuild)?;
                }
                if keyed {
                    // A fresh source's member rows, by key, in the lanes that hold anything:
                    // normally none, so this read is usually empty.
                    let lane_of: BTreeMap<String, (String, String)> = pairs.iter().filter(|(_, lane)| states.contains_key(lane))
                        .map(|(source, lane)| (member_id(source, lane), (source.clone(), lane.clone()))).collect();
                    let wanted: Vec<JobId> = lane_of.keys().cloned().map(JobId).collect();
                    for (id, bytes) in checkpoints.payloads_by_id(&member_stream(), &wanted).map_err(signal_underlying)? {
                        let Some((source, lane)) = lane_of.get(&id.0) else { continue };
                        settle(id.0.clone(), source, lane, &bytes, &mut states, &mut touched, &mut known, &mut member_writes);
                    }
                }
                for (drawer, cv, lanes, ancestors) in plans {
                    for (space, lane) in lanes {
                        let first = lane[0];
                        // A scoped basis cannot contribute outside its own wing.
                        if lane_outside_scoped_basis(first, &ancestors) { continue; }
                        let input: Vec<Vec<f32>> = lane.iter().map(|r| r.coefficients.clone()).collect();
                        // Both revisions depend on the source and lane only, so they are taken
                        // once here, not once per ancestor.
                        let identity = coefficient_identity_bytes(input.iter().map(Vec::as_slice));
                        let mut revised = format!("{}|{}|{cv}|", drawer.id, drawer.parent_node_id).into_bytes();
                        revised.extend_from_slice(&identity);
                        let source_revision = corpus_kit::content::content_digest_bytes(&revised);
                        let value_revision = corpus_kit::content::content_digest_bytes(&identity);
                        let token = first.content_version.as_ref().map(|_| format!("{}:{}:{cv}:{}", drawer.id, drawer.parent_node_id, lane.len()));
                        for node in &ancestors {
                            if node_scope.is_some_and(|ids| !ids.contains(&node.id.to_string())) { continue; }
                            let key = lane_key(node, &space);
                            // A lane with no live state restarts under the next incarnation.
                            let incarnation = previous.get(&key).and_then(|(row, _)| row.as_ref()).map_or(0, |row| row.incarnation + 1);
                            let state = states.entry(key.clone()).or_insert_with(|| LaneCentroidCheckpoint {
                                node_id: node.id.to_string().to_lowercase(), model_id: first.model_id.clone(), model_version: first.model_version.clone(),
                                generation: first.generation, incarnation,
                                accumulator: corpus_kit::IncrementalCentroid::new(space.clone(), first.coefficients.len()),
                                arctic: Default::default() });
                            let Some(contribution) = state.accumulator.add(&drawer.id, &space, source_revision.clone(), &input,
                                value_revision.clone()).map_err(|e| SignalReadError::Underlying(format!("{e:?}")))? else { continue };
                            if let Some(token) = &token { state.arctic.insert(token); }
                            member_writes.insert(member_id(&drawer.id, &key),
                                Some(LaneMemberRow { incarnation: state.incarnation, contribution, arctic_token: token.clone() }));
                            touched.insert(key);
                        }
                    }
                }
                if rebuild && member_writes.len() >= REBUILD_MEMBER_COMMIT_SIZE {
                    self.commit_member_rows(&mut member_writes, stamp)?;
                }
                let done = start + page_count;
                if let Some(observer) = &progress {
                    if done / REBUILD_PROGRESS_INTERVAL != start / REBUILD_PROGRESS_INTERVAL {
                        observer(&crate::coordinator::CentroidRebuildProgress { done, total: progress_total.max(done) });
                        reported = done;
                    }
                }
                start = done;
            }
            // The closing report, unless the last page's report already said it.
            if let Some(observer) = progress.as_ref().filter(|_| reported != start || start == 0) {
                observer(&crate::coordinator::CentroidRebuildProgress { done: start, total: start });
            }
        }
        if states.values().any(|s| s.accumulator.needs_rebuild) { owes_rebuild = true; }

        let mut writes: Vec<QueueCheckpointWrite> = Vec::new();
        let mut legacy_keys: HashSet<String> = HashSet::new();
        // Container vectors the fold publishes, written in one transaction before the checkpoint
        // commit (a revision a checkpoint names must already have its vector), and the ones they
        // replace, deleted in one transaction after it. The vectors and the checkpoints live in
        // different stores, so they cannot share one commit: a fold costs three commits whatever the
        // number of containers it touches.
        let mut upserts: Vec<ContainerVectorWrite> = Vec::new();
        let mut stale: Vec<(String, String, i64, String)> = Vec::new();
        let (mut published, mut withheld, mut retired) = (0, 0, 0);
        for key in &touched {
            let old = previous.get(key);
            let Some(state) = states.get(key).filter(|s| s.accumulator.source_count() > 0) else {
                let Some((old_row, old_bytes)) = old else { continue };
                match old_row {
                    Some(old_row) => {
                        // The lane restarts empty under the next incarnation: every member row it
                        // had is inert from here.
                        let empty = LaneCentroidCheckpoint { node_id: old_row.node_id.clone(), model_id: old_row.model_id.clone(),
                            model_version: old_row.model_version.clone(), generation: old_row.generation,
                            incarnation: old_row.incarnation + 1,
                            accumulator: corpus_kit::IncrementalCentroid::new(old_row.accumulator.space_id.clone(), old_row.accumulator.sum.len()),
                            arctic: Default::default() };
                        let bytes = serde_json::to_vec(&empty).map_err(signal_underlying)?;
                        self.bytes_written.fetch_add(bytes.len(), Relaxed);
                        writes.push(QueueCheckpointWrite { id: JobId(key.clone()), stream: centroid_stream(),
                            precondition: CheckpointPrecondition::Payload(Some(old_bytes.clone())), payload: Some(bytes) });
                        stale.push((old_row.node_id.clone(), old_row.model_id.clone(), old_row.generation, old_row.revision()));
                        self.plan_legacy_arctic(old_row, false, &mut writes, &mut legacy_keys, &mut upserts, &mut stale)?;
                    }
                    // An older-format row with nothing to fold into it: no member row of this
                    // format names it, so the row is deleted.
                    None => writes.push(QueueCheckpointWrite { id: JobId(key.clone()), stream: centroid_stream(),
                        precondition: CheckpointPrecondition::Payload(Some(old_bytes.clone())), payload: None }),
                }
                retired += 1;
                continue;
            };
            if state.accumulator.publishable() {
                upserts.push(ContainerVectorWrite::Upsert { node_id: state.node_id.clone(), span_model_id: state.model_id.clone(),
                    span_generation: state.generation, revision: state.revision(), model_version: state.model_version.clone(),
                    coefficients: state.accumulator.mean() });
                published += 1;
            } else { withheld += 1; }
            let bytes = serde_json::to_vec(state).map_err(signal_underlying)?;
            self.bytes_written.fetch_add(bytes.len(), Relaxed);
            writes.push(QueueCheckpointWrite { id: JobId(key.clone()), stream: centroid_stream(),
                precondition: CheckpointPrecondition::Payload(old.map(|(_, b)| b.clone())), payload: Some(bytes) });
            if let Some((Some(old_row), _)) = old {
                if old_row.revision() != state.revision() || !state.accumulator.publishable() {
                    stale.push((old_row.node_id.clone(), old_row.model_id.clone(), old_row.generation, old_row.revision()));
                }
            }
            self.plan_legacy_arctic(state, true, &mut writes, &mut legacy_keys, &mut upserts, &mut stale)?;
        }
        for (id, row) in &member_writes {
            let payload = row.as_ref().map(serde_json::to_vec).transpose().map_err(signal_underlying)?;
            self.bytes_written.fetch_add(payload.as_ref().map_or(0, Vec::len), Relaxed);
            writes.push(QueueCheckpointWrite { id: JobId(id.clone()), stream: member_stream(), precondition: CheckpointPrecondition::None, payload });
        }
        // VectorStore and the checkpoint HLC both take epoch milliseconds.
        vectors.write_container_vectors(&upserts, now_millis).map_err(|e| SignalReadError::Underlying(format!("{e:?}")))?;
        // A lost fenced commit is `CentroidCommitLost`; callers that run after a committed
        // canonical write retry on it (see `fold_derived_source_mutation` and
        // `fold_impatient_capture_centroids`). The test seam loses
        // the commit the same way, before any checkpoint row is written.
        if self.commit_losses.try_update(Relaxed, Relaxed, |n| n.checked_sub(1)).is_ok() {
            return Err(SignalReadError::CentroidCommitLost);
        }
        if !checkpoints.commit(&writes, stamp).map_err(signal_underlying)? {
            return Err(SignalReadError::CentroidCommitLost);
        }
        let deletes = |stale: Vec<(String, String, i64, String)>| -> Vec<ContainerVectorWrite> {
            stale.into_iter().map(|(node_id, span_model_id, span_generation, revision)|
                ContainerVectorWrite::Delete { node_id, span_model_id, span_generation, revision }).collect()
        };
        vectors.write_container_vectors(&deletes(stale), now_millis).map_err(|e| SignalReadError::Underlying(format!("{e:?}")))?;
        if rebuild && node_scope.is_none() {
            let mut legacy_stale = Vec::new();
            for bytes in checkpoints.payloads(&centroid_stream()).map_err(signal_underlying)? {
                if let Ok(legacy) = serde_json::from_slice::<ContainerCheckpoint>(&bytes) {
                    if !states.values().any(|s| s.node_id == legacy.node_id && s.model_id == legacy.model_id
                        && s.generation == legacy.span_generation && s.accumulator.publishable() && s.arctic.count > 0) {
                        checkpoints.delete(&centroid_id(&legacy.node_id), &centroid_stream()).map_err(signal_underlying)?;
                        legacy_stale.push((legacy.node_id, legacy.model_id, legacy.span_generation, legacy.revision));
                        retired += 1;
                    }
                }
            }
            vectors.write_container_vectors(&deletes(legacy_stale), now_millis).map_err(|e| SignalReadError::Underlying(format!("{e:?}")))?;
        }
        if owes_rebuild { self.mark_container_centroids_dirty(handle, now_millis)?; }
        let model_id = arctic_model.unwrap_or_else(|| "all-serving-lanes".into());
        let span_generation = vectors.serving_generation(&model_id).map_err(|e| SignalReadError::Underlying(format!("{e:?}")))?;
        Ok(ContainerBuildReport { published, withheld, retired, model_id, span_generation })
    }
}
