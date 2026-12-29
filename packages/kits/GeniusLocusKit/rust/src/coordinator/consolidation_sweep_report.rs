//! `EstateCoordinator::consolidation_sweep_report`: Sweep with the full report (metrics for the
//! D10/D11 defrag policy).
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// Sweep with the full report (metrics for the D10/D11 defrag policy).
    /// `now_ms` is epoch milliseconds; config durations remain seconds.
    pub fn consolidation_sweep_report(
        &self,
        handle: &EstateHandle,
        now_ms: i64,
        config: &crate::brain::consolidation_cycle::ConsolidationConfig,
        limit: Option<usize>,
    ) -> Result<crate::brain::consolidation_cycle::ConsolidationSweepReport, VerbDispatchError>
    {
        // Snapshot the host-installed policy once for every rendering in this sweep,
        // including defrag, which regenerates by invoking the same sweep.
        let render_limits = self.duty_limits(handle).reference_expansion_limits;
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        use crate::brain::consolidation_cycle::ConsolidationSweepReport;
        use crate::brain::fingerprint_lane::DISTILLATION_LANE_MODEL_ID;
        use locus_kit::drawer_operational::DrawerFeatureFlags;
        use std::collections::{BTreeMap, BTreeSet};

        let none = ConsolidationSweepReport {
            new_vague_items: 0,
            fold_ins: 0,
            fold_in_rejections: 0,
            repaired_items: 0,
        };
        let estate = self.estate_for_verb(handle)?;
        // The sweep reads recall traces: queued ones count, so drain them first.
        // Epoch milliseconds to seconds for the drain's telemetry clock.
        self.drain_recall_traces(handle, now_ms as f64 / 1000.0);
        let vector_store = match self.vector_store_for(handle) {
            Some(vs) => vs,
            None => return Ok(none),
        };

        // ── §D.6 #4 repair prologue: restamp under-tiered vague drawers ───
        // Before the candidate pool is built, scan all vague drawers and
        // promote any whose sensitivity tier is below the MAX of their
        // constituents. This repairs rows that predate sensitivity inheritance.
        // Bounded by all_drawers_bounded(None)
        // — the same corpus budget as distillation health scans. Idempotent:
        // a correctly-stamped drawer is not touched (max == current). A
        // positive repaired_items count in the report signals the estate
        // contained pre-existing under-tiered rows (§D.6 #4 piggyback ruling).
        let mut repaired_items: usize = 0;
        {
            use locus_kit::provenance::Sensitivity;
            use substrate_kernel::bit_field;

            let all = estate
                .all_drawers_bounded(None)
                .map_err(|e| remap("consolidationSweepReport", "", e))?;

            for vague in all.iter().filter(|d| (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0) {
                // Look up constituent IDs via the _consolidated_from tunnels.
                let constituent_ids = estate
                    .constituent_ids_for_vague_item(&vague.id)
                    .map_err(|e| remap("consolidationSweepReport", "", e))?;
                if constituent_ids.is_empty() {
                    continue;
                }

                // Compute max adjective and provenance sensitivity over constituents
                // AND the vague item itself (monotone ceiling: only ever promote).
                // The adjective tier decides who may read the vague item, so
                // every adjective level here is read up (LOCUSKIT_SPEC § B-8c): an
                // off-tier constituent counts as the tier above it, never as
                // Normal. The adjective max is compared with the vague item's
                // STORED raw, so an off-tier vague item is restamped at its
                // read-up tier.
                // Provenance tiers decode fail-closed (an undeclared raw reads
                // as Secret) and the max is compared with the vague item's
                // decoded tier.
                let vague_adj_raw = bit_field::extract_field(vague.adjective_bitmap, 6, 6);
                let vague_prov_raw = Sensitivity::from_provenance_fail_closed(vague.provenance).raw_value();
                let mut max_adj_raw = vague.adjective_sensitivity_read_up().raw_value();
                let mut max_prov_raw = vague_prov_raw;
                for cid in &constituent_ids {
                    if let Ok(Some(constituent)) = estate.get_drawer(cid) {
                        let c_adj = constituent.adjective_sensitivity_read_up().raw_value();
                        let c_prov = Sensitivity::from_provenance_fail_closed(constituent.provenance).raw_value();
                        if c_adj > max_adj_raw { max_adj_raw = c_adj; }
                        if c_prov > max_prov_raw { max_prov_raw = c_prov; }
                    }
                }

                // If the vague drawer is already at or above the max tier, skip.
                if max_adj_raw == vague_adj_raw && max_prov_raw == vague_prov_raw {
                    continue;
                }

                // Promote the vague drawer's adjective and provenance bitmaps.
                // Preserve all other adjective and provenance bits unchanged.
                let new_adj = bit_field::write_field(max_adj_raw, vague.adjective_bitmap, 6, 6);
                let new_prov = bit_field::write_field(max_prov_raw, vague.provenance, 30, 6);
                if new_adj != vague.adjective_bitmap {
                    estate
                        .repair_adjective_bitmap(&vague.id, new_adj, now_ms)
                        .map_err(|e| remap("consolidationSweepReport", "", e))?;
                }
                if new_prov != vague.provenance {
                    estate
                        .repair_provenance_bitmap(&vague.id, new_prov, now_ms)
                        .map_err(|e| remap("consolidationSweepReport", "", e))?;
                }

                // Restamp every _consolidated_from tunnel for this vague drawer
                // with max(vague, constituent) sensitivity in bits 6–11. The
                // max_adj_raw now equals the vague's promoted value, so every
                // tunnel is floored at max_adj_raw.
                let stamped_adj_bitmap = bit_field::write_field(max_adj_raw, 0i64, 6, 6);
                for cid in &constituent_ids {
                    let tid = format!("_consolidated_from:{}:{}", vague.id, cid);
                    // stamp_tunnel_adjective_bitmap is idempotent: writing the
                    // same value again on a correctly-stamped tunnel is harmless.
                    let _ = estate.stamp_tunnel_adjective_bitmap(&tid, stamped_adj_bitmap);
                }

                repaired_items += 1;
            }
        }

        // ── §3.1 step 1: candidate pool — aged (D1/D2), recall-quiet (D3),
        // not represented, not vague-at-cap. Bounded page walk (D9).
        // Durations are seconds; scale them to match filed_at and now_ms.
        // ISO formatting already accepts milliseconds, so the instant is unscaled.
        let age_cutoff = now_ms - config.minimum_age_seconds * 1000;
        let recall_cutoff_iso = persistence_kit::timestamp::format_iso8601(
            now_ms - config.recall_quiet_seconds * 1000);
        let now_iso = persistence_kit::timestamp::format_iso8601(now_ms);
        let recently_recalled: BTreeSet<String> = estate
            .recent_recall_traces(&recall_cutoff_iso, &now_iso)
            .map_err(|e| remap("consolidationSweepReport", "", e))?
            .into_iter()
            .map(|t| t.target)
            .collect();

        let mut pool: Vec<locus_kit::drawer::Drawer> = Vec::new();
        let mut cursor: Option<String> = None;
        let mut examined: usize = 0;
        while examined < config.max_candidates_per_sweep {
            let page_limit = std::cmp::min(500, config.max_candidates_per_sweep - examined);
            let page = estate
                .active_drawers_after(cursor.as_deref(), page_limit)
                .map_err(|e| remap("consolidationSweepReport", "", e))?;
            if page.is_empty() {
                break;
            }
            cursor = page.last().map(|d| d.id.clone());
            examined += page.len();
            for drawer in page {
                if drawer.filed_at > age_cutoff {
                    continue;
                }
                if (drawer.operational_bitmap & DrawerFeatureFlags::REPRESENTED_BY_VAGUE) != 0 {
                    continue;
                }
                let is_vague =
                    (drawer.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0;
                if is_vague && drawer.vague_level() >= config.vague_level_cap {
                    continue;
                }
                if recently_recalled.contains(&drawer.id) {
                    continue;
                }
                pool.push(drawer);
            }
        }
        if pool.is_empty() {
            return Ok(ConsolidationSweepReport {
                new_vague_items: 0,
                fold_ins: 0,
                fold_in_rejections: 0,
                repaired_items,
            });
        }

        // Fingerprints from the distillation-features-v1 lane; items without
        // one re-enter the pool once the encode rider has written theirs. A
        // CorpusKit-tombstoned drawer is not clustered: it leaves the pool
        // before its fingerprint is read, and the neighbour reads below drop it.
        let live = self.live_content_filter(handle);
        let live_pool_ids: std::collections::HashSet<String> = live
            .live_ids(pool.iter().map(|d| d.id.clone()).collect())
            .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "consolidationSweepReport".to_string(),
                reason: format!("tombstone read: {e}"),
            }))?
            .into_iter()
            .collect();
        let mut engrams: BTreeMap<String, substrate_types::Fingerprint256> = BTreeMap::new();
        for drawer in pool.iter().filter(|d| live_pool_ids.contains(&d.id)) {
            let stored = vector_store
                .vectors_for_item(&drawer.id)
                .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                    verb: "consolidationSweepReport".to_string(),
                    reason: format!("vectors_for_item: {e:?}"),
                }))?;
            if let Some(fp) = stored.iter().find(|v| v.model_id == DISTILLATION_LANE_MODEL_ID) {
                engrams.insert(drawer.id.clone(), fp.engram);
            }
        }
        let clusterable: Vec<&locus_kit::drawer::Drawer> =
            pool.iter().filter(|d| engrams.contains_key(&d.id)).collect();
        if clusterable.is_empty() {
            return Ok(ConsolidationSweepReport {
                new_vague_items: 0,
                fold_ins: 0,
                fold_in_rejections: 0,
                repaired_items,
            });
        }

        // ── D4: configured ceiling wins; otherwise derive p10 of the
        // measured pairwise distribution over a bounded sample.
        let ceiling: u32 = match config.hamming_ceiling {
            Some(c) => c,
            None => {
                let sample: Vec<&substrate_types::Fingerprint256> = clusterable
                    .iter()
                    .take(64)
                    .filter_map(|d| engrams.get(&d.id))
                    .collect();
                let mut distances: Vec<u32> = Vec::new();
                for i in 0..sample.len() {
                    for j in (i + 1)..sample.len() {
                        distances.push(substrate_types::hamming::distance(
                            sample[i], sample[j], 4,
                        ));
                    }
                }
                if distances.is_empty() {
                    return Ok(ConsolidationSweepReport {
                        new_vague_items: 0,
                        fold_ins: 0,
                        fold_in_rejections: 0,
                        repaired_items,
                    });
                }
                distances.sort_unstable();
                // p10 index, clamped at zero.
                let idx = (distances.len() / 10).saturating_sub(1);
                distances[idx.min(distances.len() - 1)]
            }
        };

        // ── §3.1 steps 2–3 + §5.1 edge typing:
        //   non-vague↔non-vague → union; non-vague↔vague → fold candidate
        //   (regardless of pool membership); vague↔vague → union (§5.4).
        let pool_by_id: BTreeMap<String, &locus_kit::drawer::Drawer> =
            clusterable.iter().map(|d| (d.id.clone(), *d)).collect();
        let mut parent: BTreeMap<String, String> = BTreeMap::new();
        fn find(parent: &mut BTreeMap<String, String>, x: &str) -> String {
            let mut root = x.to_string();
            while let Some(p) = parent.get(&root) {
                if *p == root {
                    break;
                }
                root = p.clone();
            }
            parent.insert(x.to_string(), root.clone());
            root
        }
        let mut nearest_vague: BTreeMap<String, (String, u32)> = BTreeMap::new();
        let mut off_pool_matches: BTreeMap<String, Vec<(String, u32)>> = BTreeMap::new();
        let mut off_pool_ids: BTreeSet<String> = BTreeSet::new();
        let is_fold_target = |d: &locus_kit::drawer::Drawer| {
            (d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0
                && matches!(
                    d.state(),
                    locus_kit::adjectives::State::Active
                        | locus_kit::adjectives::State::Accepted
                        | locus_kit::adjectives::State::Contested
                )
        };
        for drawer in &clusterable {
            parent.entry(drawer.id.clone()).or_insert_with(|| drawer.id.clone());
            let probe = match engrams.get(&drawer.id) {
                Some(e) => e,
                None => continue,
            };
            let d_vague = (drawer.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0;
            let matches = live
                .nearest(&vector_store, probe, DISTILLATION_LANE_MODEL_ID, config.neighbor_probe_limit, synapsekit::engine::metric::DenseMetric::HAMMING)
                .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                    verb: "consolidationSweepReport".to_string(),
                    reason: format!("find_nearest: {e}"),
                }))?;
            for m in matches {
                if m.item_id == drawer.id {
                    continue;
                }
                let dist = m.distance as u32;
                if let Some(mate) = pool_by_id.get(&m.item_id) {
                    let m_vague =
                        (mate.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0;
                    match (d_vague, m_vague) {
                        (false, false) | (true, true) => {
                            if dist <= ceiling {
                                parent
                                    .entry(mate.id.clone())
                                    .or_insert_with(|| mate.id.clone());
                                let ra = find(&mut parent, &drawer.id);
                                let rb = find(&mut parent, &mate.id);
                                if ra != rb {
                                    parent.insert(ra, rb);
                                }
                            }
                        }
                        (false, true) => {
                            let e = nearest_vague.get(&drawer.id);
                            if is_fold_target(mate) && e.map(|(_, d0)| dist < *d0).unwrap_or(true) {
                                nearest_vague.insert(drawer.id.clone(), (mate.id.clone(), dist));
                            }
                        }
                        (true, false) => {
                            let e = nearest_vague.get(&mate.id);
                            if is_fold_target(drawer) && e.map(|(_, d0)| dist < *d0).unwrap_or(true) {
                                nearest_vague.insert(mate.id.clone(), (drawer.id.clone(), dist));
                            }
                        }
                    }
                } else {
                    off_pool_ids.insert(m.item_id.clone());
                    if !d_vague {
                        off_pool_matches
                            .entry(drawer.id.clone())
                            .or_default()
                            .push((m.item_id.clone(), dist));
                    }
                }
            }
        }
        // Resolve off-pool matches; fold targets are the vague items whose
        // state is active, accepted or contested (R-150). Pending is not a
        // target: it has no supersede edge, so a fold into it would be an
        // illegal pending -> superseded transition.
        let off_pool_vec: Vec<&str> = off_pool_ids.iter().map(|s| s.as_str()).collect();
        let off_pool = estate
            .get_drawers(&off_pool_vec)
            .map_err(|e| remap("consolidationSweepReport", "", e))?;
        let mut fold_target_by_id: BTreeMap<String, locus_kit::drawer::Drawer> = off_pool
            .into_iter()
            .filter(|d| is_fold_target(d))
            .map(|d| (d.id.clone(), d))
            .collect();
        for drawer in &clusterable {
            if is_fold_target(drawer) {
                fold_target_by_id.insert(drawer.id.clone(), (*drawer).clone());
            }
        }
        for (drawer_id, matches) in &off_pool_matches {
            for (mid, dist) in matches {
                if fold_target_by_id.contains_key(mid) {
                    let e = nearest_vague.get(drawer_id);
                    if e.map(|(_, d0)| dist < d0).unwrap_or(true) {
                        nearest_vague.insert(drawer_id.clone(), (mid.clone(), *dist));
                    }
                }
            }
        }

        // ── §5.1 fold-ins first; rejections feed D10.
        let mut fold_groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut fold_in_rejections: usize = 0;
        let mut folded_ids: BTreeSet<String> = BTreeSet::new();
        for drawer in &clusterable {
            let (vid, dist) = match nearest_vague.get(&drawer.id) {
                Some(c) => c,
                None => continue,
            };
            let vague_item = match fold_target_by_id.get(vid) {
                Some(v) => v,
                None => continue,
            };
            if *dist <= ceiling {
                let folded_level =
                    if (drawer.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0 {
                        drawer.vague_level()
                    } else {
                        0
                    };
                if std::cmp::max(vague_item.vague_level(), folded_level + 1)
                    > config.vague_level_cap
                {
                    continue;
                }
                fold_groups.entry(vid.clone()).or_default().push(drawer.id.clone());
                folded_ids.insert(drawer.id.clone());
            } else {
                fold_in_rejections += 1;
            }
        }
        let mut fold_ins: usize = 0;
        for (vague_id, folded) in &fold_groups {
            if let Some(cap) = limit {
                if fold_ins >= cap {
                    break;
                }
            }
            let vague_item = match fold_target_by_id.get(vague_id) {
                Some(v) => v.clone(),
                None => continue,
            };
            let existing = estate
                .constituent_ids_for_vague_item(vague_id)
                .map_err(|e| remap("consolidationSweepReport", "", e))?;
            let mut enlarged: Vec<String> = existing.clone();
            for fid in folded {
                if !enlarged.contains(fid) {
                    enlarged.push(fid.clone());
                }
            }
            if enlarged.len() < config.minimum_cluster_size {
                continue;
            }
            let enlarged_refs: Vec<&str> = enlarged.iter().map(|s| s.as_str()).collect();
            let mut constituents = estate
                .get_drawers(&enlarged_refs)
                .map_err(|e| remap("consolidationSweepReport", "", e))?;
            constituents.sort_by(|a, b| (a.filed_at, &a.id).cmp(&(b.filed_at, &b.id)));
            let (rendering, fingerprint) =
                match Self::compose_and_distill(&constituents, config, render_limits) {
                    Some(r) => r,
                    None => continue,
                };
            let max_constituent_level = constituents
                .iter()
                .map(|c| {
                    if (c.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0 {
                        c.vague_level()
                    } else {
                        0
                    }
                })
                .max()
                .unwrap_or(0);
            let level = std::cmp::max(vague_item.vague_level(), 1 + max_constituent_level);
            if level > config.vague_level_cap {
                continue;
            }
            // Fold-in v2 is a fresh derived row: same subject rule as the
            // new-cluster path — never born as debt. Computed before
            // `rendering` moves into the constructor.
            let v2_subject_line = crate::brain::consolidation_cycle::vague_subject(&rendering);
            let mut v2 = locus_kit::drawer::Drawer::new(
                uuid::Uuid::new_v4().to_string(),
                rendering,
                vague_item.parent_node_id.clone(),
                "consolidation-daemon",
                now_ms,
                vague_item.embedding_model_id.clone(),
            );
            v2.lineage_id = vague_item.lineage_id;
            v2.subject = Some(v2_subject_line);
            v2.subject_pipeline_version = Some(crate::brain::consolidation_cycle::CONSOLIDATION_SUBJECT_PIPELINE.to_string());
            v2.subject_at = Some(now_ms);
            // Privacy marks inherit (LOCUSKIT_SPEC § derived drawers): the
            // fold-in carries the vault-class bit 30 when the prior vague item
            // or any constituent is vault-sourced (bit 30 or the vault-import
            // rule, so an unmarked vault drawer counts). Exportability stays
            // born private (raw 0 in the adjective bitmap below), the strictest
            // value.
            let v2_vault_class = if vague_item.is_vault_sourced() || constituents.iter().any(|c| c.is_vault_sourced()) {
                DrawerFeatureFlags::IS_VAULT_CLASS
            } else {
                0
            };
            v2.operational_bitmap = DrawerFeatureFlags::IS_VAGUE
                | (((level as i64) & 0b11) << DrawerFeatureFlags::VAGUE_LEVEL_SHIFT)
                | v2_vault_class;
            // Sensitivity inheritance (§D.1 monotone ceiling): fold-in v2 carries the MAX
            // adjective and provenance sensitivity over the enlarged constituent set and the
            // prior vague item. A fold-in must never lower the tier — cookbook §2.3 bits 6–11
            // (adjective) and §2.5 bits 30–35 (provenance at capture).
            {
                use substrate_kernel::bit_field;
                use locus_kit::adjectives::AdjectiveSensitivity;
                use locus_kit::provenance::Sensitivity;
                // Read up (LOCUSKIT_SPEC § B-8c): an off-tier adjective level
                // counts as the tier above it, so the fold-in never carries a
                // lower tier than a member the reader could not read.
                let prior_adj_raw = vague_item.adjective_sensitivity_read_up().raw_value();
                let prior_prov_raw = Sensitivity::from_provenance_fail_closed(vague_item.provenance).raw_value();
                let max_adj_raw = constituents.iter().fold(prior_adj_raw, |best, d| {
                    let r = d.adjective_sensitivity_read_up().raw_value();
                    if r > best { r } else { best }
                });
                let max_prov_raw = constituents.iter().fold(prior_prov_raw, |best, d| {
                    let r = Sensitivity::from_provenance_fail_closed(d.provenance).raw_value();
                    if r > best { r } else { best }
                });
                // Every adjective level above is a declared tier (read up),
                // and every provenance level is a fail-closed decode, so the
                // provenance max is already a declared tier's raw.
                let max_adj = AdjectiveSensitivity::from_raw_upward(max_adj_raw);
                v2.adjective_bitmap = bit_field::write_field(max_adj.raw_value(), 0i64, 6, 6);
                v2.provenance = bit_field::write_field(max_prov_raw, 0i64, 30, 6);
            }
            estate
                .fold_in_transactionally(
                    &v2,
                    vague_id,
                    &enlarged_refs,
                    "consolidation-daemon",
                    now_ms,
                )
                .map_err(|e| remap("consolidationSweepReport", "", e))?;
            if fingerprint != substrate_types::Fingerprint256::ZERO {
                vector_store
                    .add_vector(&v2.id, &fingerprint, DISTILLATION_LANE_MODEL_ID, "1", now_ms)
                    .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                        verb: "consolidationSweepReport".to_string(),
                        reason: format!("add_vector: {e:?}"),
                    }))?;
            }
            fold_ins += 1;
        }

        // ── §3.2: new clusters from the remaining components.
        let mut components: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let ids: Vec<String> = clusterable.iter().map(|d| d.id.clone()).collect();
        for id in &ids {
            let root = find(&mut parent, id);
            components.entry(root).or_default().push(id.clone());
        }
        let mut produced: usize = 0;
        for member_ids in components.values() {
            if let Some(cap) = limit {
                if produced + fold_ins >= cap {
                    break;
                }
            }
            let mut constituents: Vec<locus_kit::drawer::Drawer> = member_ids
                .iter()
                .filter(|id| !folded_ids.contains(*id))
                .filter_map(|id| pool_by_id.get(id).map(|d| (*d).clone()))
                .collect();
            if constituents.len() < config.minimum_cluster_size {
                continue;
            }
            constituents.sort_by(|a, b| (a.filed_at, &a.id).cmp(&(b.filed_at, &b.id)));
            let product_level = 1 + constituents
                .iter()
                .map(|c| {
                    if (c.operational_bitmap & DrawerFeatureFlags::IS_VAGUE) != 0 {
                        c.vague_level()
                    } else {
                        0
                    }
                })
                .max()
                .unwrap_or(0);
            if product_level > config.vague_level_cap {
                continue;
            }
            let (rendering, fingerprint) =
                match Self::compose_and_distill(&constituents, config, render_limits) {
                    Some(r) => r,
                    None => continue,
                };
            // Privacy marks inherit (LOCUSKIT_SPEC § derived drawers): the vague
            // drawer carries the vault-class bit 30 when any constituent is
            // vault-sourced (bit 30 or the vault-import rule); its exportability
            // is born private (raw 0 in the adjective bitmap below), the
            // strictest value.
            let vault_class = if constituents.iter().any(|c| c.is_vault_sourced()) {
                DrawerFeatureFlags::IS_VAULT_CLASS
            } else {
                0
            };
            let vague_bitmap: i64 = DrawerFeatureFlags::IS_VAGUE
                | (((product_level as i64) & 0b11) << DrawerFeatureFlags::VAGUE_LEVEL_SHIFT)
                | vault_class;
            // Derived writers emit their own subject at creation: a
            // vague item must never be born as subject debt. Computed before
            // `rendering` moves into the constructor.
            let vague_subject_line = crate::brain::consolidation_cycle::vague_subject(&rendering);
            let mut vague = locus_kit::drawer::Drawer::new(
                uuid::Uuid::new_v4().to_string(),
                rendering,
                constituents[0].parent_node_id.clone(),
                "consolidation-daemon",
                now_ms,
                constituents[0].embedding_model_id.clone(),
            );
            vague.operational_bitmap = vague_bitmap;
            vague.subject = Some(vague_subject_line);
            vague.subject_pipeline_version = Some(crate::brain::consolidation_cycle::CONSOLIDATION_SUBJECT_PIPELINE.to_string());
            vague.subject_at = Some(now_ms);
            // Sensitivity inheritance (§D.1): the new vague drawer carries the MAX adjective
            // and provenance sensitivity over all constituents — cookbook §2.3 bits 6–11
            // (adjective) and §2.5 bits 30–35 (provenance at capture). Source tier flows to
            // derived artifact; no constituent's sensitivity is ever silently downgraded.
            {
                use substrate_kernel::bit_field;
                use locus_kit::adjectives::AdjectiveSensitivity;
                use locus_kit::provenance::Sensitivity;
                // Read up (LOCUSKIT_SPEC § B-8c): an off-tier constituent
                // counts as the tier above it, never as Normal.
                let max_adj_raw = constituents.iter().fold(0i64, |best, d| {
                    let r = d.adjective_sensitivity_read_up().raw_value();
                    if r > best { r } else { best }
                });
                // Provenance decodes fail-closed (an undeclared raw reads as
                // Secret); the fold starts at Normal's raw, so the max is
                // always a declared tier's raw.
                let max_prov_raw = constituents.iter().fold(Sensitivity::Normal.raw_value(), |best, d| {
                    let r = Sensitivity::from_provenance_fail_closed(d.provenance).raw_value();
                    if r > best { r } else { best }
                });
                let max_adj = AdjectiveSensitivity::from_raw_upward(max_adj_raw);
                vague.adjective_bitmap = bit_field::write_field(max_adj.raw_value(), 0i64, 6, 6);
                vague.provenance = bit_field::write_field(max_prov_raw, 0i64, 30, 6);
            }
            let constituent_refs: Vec<&str> =
                constituents.iter().map(|c| c.id.as_str()).collect();
            estate
                .consolidate_transactionally(
                    &vague,
                    &constituent_refs,
                    "consolidation-daemon",
                    now_ms,
                )
                .map_err(|e| remap("consolidationSweepReport", "", e))?;
            if fingerprint != substrate_types::Fingerprint256::ZERO {
                vector_store
                    .add_vector(&vague.id, &fingerprint, DISTILLATION_LANE_MODEL_ID, "1", now_ms)
                    .map_err(|e| VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                        verb: "consolidationSweepReport".to_string(),
                        reason: format!("add_vector: {e:?}"),
                    }))?;
            }
            produced += 1;
        }
        Ok(ConsolidationSweepReport {
            new_vague_items: produced,
            fold_ins,
            fold_in_rejections,
            repaired_items,
        })
    }
}
