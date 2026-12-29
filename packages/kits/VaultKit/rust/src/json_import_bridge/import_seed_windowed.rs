//! Over 150 lines: one function whose body cannot be split without a logic edit.

use std::collections::{BTreeMap, BTreeSet};

use crate::error::{verb_dispatch_failure, locus_kit_failure, VaultKitError};
use crate::json_string::json_string;
use crate::lock_coordinator::lock_coordinator;
use crate::sha256_hex::sha256_hex;

use super::import_defaults::ADDED_BY;
use super::{
    build_frames, seed_lineage_ids, JsonImportBridge, JsonImportReport, JsonSeedFile, JsonSeedRecord,
    SeedImportRequest,
};

impl JsonImportBridge {
    pub(crate) fn import_seed_windowed(
        &mut self,
        request: SeedImportRequest<'_>,
    ) -> Result<JsonImportReport, VaultKitError> {
        let SeedImportRequest {
            seed_path,
            handle,
            default_wing,
            now,
            progress,
            mode,
            window_size,
        } = request;
        // Phase 1 — byte ceiling charged from the on-disk size BEFORE the
        // file is read (palace pattern), then parse + total validation
        // (phase 2). Zero estate interaction until both pass.
        let metadata = std::fs::metadata(seed_path)
            .map_err(|_| VaultKitError::AdapterError(format!("seed file not found at {}", seed_path.display())))?;
        let on_disk_bytes = metadata.len() as usize;
        if on_disk_bytes > self.limits.max_seed_file_bytes {
            return Err(VaultKitError::AdapterError(format!(
                "seed file exceeds byte ceiling: {} bytes > limit {} at {}",
                on_disk_bytes,
                self.limits.max_seed_file_bytes,
                seed_path.display()
            )));
        }
        let data = std::fs::read(seed_path).map_err(|e| {
            VaultKitError::AdapterError(format!(
                "seed file could not be read at {}: {e}",
                seed_path.display()
            ))
        })?;
        let file = JsonSeedFile::parse(&data, &self.limits, now)?;

        let mut coordinator = lock_coordinator(&self.coordinator);
        let occupied = Self::occupied_lineage_ids_in(&coordinator, handle, &seed_lineage_ids(&file))?;
        let present = Self::present_records_in(&coordinator, &file, handle, &occupied.lineage_ids, default_wing)?;

        coordinator.set_encode_speed(handle, mode);

        let mut report = JsonImportReport {
            seed_name: file.name.clone(),
            drawers_already_present: present.len(),
            ..Default::default()
        };

        // Phase 4 — pure frame build in file order, for the records still
        // to write.
        let to_write: Vec<JsonSeedRecord> = file
            .records
            .iter()
            .filter(|record| !present.contains_key(&record.id))
            .cloned()
            .collect();
        let frames = build_frames(&to_write, default_wing);

        // Phase 5 — windowed bulk write: one transaction per window,
        // report bookkeeping advancing per COMMITTED window (a mid-import
        // failure reports only rows that actually landed). The record-id →
        // drawer map is built from the returned
        // drawers, which `capture_batch` yields in input order.
        let mut drawers_by_record_id: std::collections::HashMap<String, locus_kit::drawer::Drawer> =
            std::collections::HashMap::with_capacity(to_write.len());
        // Records already present count as processed so progress reports the
        // seed's true total from the first tick.
        let mut processed: usize = present.len();
        let total = file.records.len();
        let mut start = 0;
        while start < frames.len() {
            let end = (start + window_size).min(frames.len());
            let written = coordinator
                .capture_batch(handle, frames[start..end].to_vec(), now)
                .map_err(verb_dispatch_failure)?;
            for (record, drawer) in to_write[start..end].iter().zip(written) {
                drawers_by_record_id.insert(record.id.clone(), drawer);
                report.drawers_written += 1;
                processed += 1;
                if processed % 10 == 0 {
                    if let Some(p) = &progress {
                        p(processed, total);
                    }
                }
            }
            start = end;
        }

        {
            let estate = coordinator
                .estate_for(handle)
                .map_err(|e| VaultKitError::VerbError(format!("{e}")))?;
            for record in &file.records {
                let Some(ref subject) = record.subject else { continue };
                let write_to = match present.get(&record.id) {
                    Some(existing) if existing.subject_missing => Some(existing.drawer_id.as_str()),
                    Some(_) => None,
                    None => Some(drawers_by_record_id[&record.id].id.as_str()),
                };
                if let Some(drawer_id) = write_to {
                    estate
                        .set_subject_representation(
                            drawer_id,
                            subject,
                            locus_kit::drawer_store::SUBJECT_PIPELINE_IMPORT_V1,
                            now,
                        )
                        .map_err(|e| locus_kit_failure("setSubjectRepresentation", e))?;
                }
                report.subjects_provided += 1;
            }
        }
        report.subjects_debt = file.records.len() as i64 - report.subjects_provided;

        // Every record's drawer id, written now or already present, keyed by
        // record id. The relationship pass resolves fact and tunnel
        // endpoints through it.
        let mut drawer_id_by_record_id: BTreeMap<String, String> = drawers_by_record_id
            .iter()
            .map(|(record_id, drawer)| (record_id.clone(), drawer.id.clone()))
            .collect();
        for (record_id, existing) in &present {
            drawer_id_by_record_id.insert(record_id.clone(), existing.drawer_id.clone());
        }
        report.drawer_id_by_record_id = drawer_id_by_record_id.clone();

        // Phase 6 — relationship pass. Facts and tunnels resolve their
        // endpoints through the id → drawer map (the validator guaranteed
        // every reference resolves, so a miss here is impossible by
        // construction). Facts anchor to the record's drawer and inherit
        // its bitmaps through the standard KG fact seam.
        //
        // A fact or tunnel can already exist only where its anchor (fact) or
        // source (tunnel) record was already present: a record written now
        // has no relationships yet. For those, the anchor's active facts and
        // the source's active tunnels are read once (indexed by drawer) and
        // each seed relationship consumes at most one matching stored one, so
        // a re-sent seed never duplicates a relationship an earlier run
        // filed, and a fact filed twice in the seed is still filed twice.
        let mut stored_facts: std::collections::HashMap<String, Vec<locus_kit::kg_fact::KGFact>> =
            std::collections::HashMap::new();
        coordinator
            .begin_deferred_fact_vectors(handle)
            .map_err(|e| VaultKitError::VerbError(format!("fact vectors: {e}")))?;
        let facts_filed = (|| -> Result<(), VaultKitError> {
        for fact in &file.facts {
            let anchor_id = &drawer_id_by_record_id[&fact.record_id];
            if present.contains_key(&fact.record_id) {
                if !stored_facts.contains_key(anchor_id) {
                    let facts = coordinator
                        .estate_for(handle)
                        .map_err(|e| VaultKitError::VerbError(format!("{e}")))?
                        .kg_facts_for_drawer(anchor_id)
                        .map_err(|e| locus_kit_failure("kgFacts", e))?;
                    stored_facts.insert(anchor_id.clone(), facts);
                }
                let stored = stored_facts.get_mut(anchor_id).expect("inserted above");
                if let Some(hit) = stored.iter().position(|f| {
                    f.subject == fact.subject && f.predicate == fact.predicate && f.object == fact.object
                }) {
                    stored.remove(hit);
                    report.facts_already_present += 1;
                    continue;
                }
            }
            let origin = locus_kit::kg_fact::KGFactOrigin {
                added_by: ADDED_BY.to_string(),
                foreign_source_key: String::new(),
                foreign_record_id: String::new(),
            };
            coordinator
                .add_kg_fact_with_origin(
                    handle,
                    &fact.subject,
                    &fact.predicate,
                    &fact.object,
                    anchor_id,
                    &origin,
                    now,
                )
                .map_err(verb_dispatch_failure)?;
            report.facts_written += 1;
        }
        Ok(())
        })();
        let facts_paid = coordinator
            .end_deferred_fact_vectors(handle, now)
            .map_err(|e| VaultKitError::VerbError(format!("fact vectors: {e}")))?;
        facts_filed?;
        if facts_paid > 0 {
            eprintln!("[json-import] fact vectors paid in encoder batches after the relationship pass");
        }

        if !file.tunnels.is_empty() {
            // Endpoint wing/room names resolved once for every endpoint
            // (batch-returned drawers carry node ids, not names). The
            // estate's resolver walks a chest parent up to its room.
            let mut parent_node_id_by_drawer_id: std::collections::HashMap<String, String> =
                std::collections::HashMap::new();
            for drawer in drawers_by_record_id.values() {
                parent_node_id_by_drawer_id.insert(drawer.id.clone(), drawer.parent_node_id.clone());
            }
            for existing in present.values() {
                parent_node_id_by_drawer_id
                    .insert(existing.drawer_id.clone(), existing.parent_node_id.clone());
            }
            let parent_ids: Vec<String> = parent_node_id_by_drawer_id
                .values()
                .cloned()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let node_names = coordinator
                .estate_for(handle)
                .map_err(|e| VaultKitError::VerbError(format!("{e}")))?
                .resolve_drawer_node_names(&parent_ids)
                .map_err(|e| locus_kit_failure("resolveNodeNames", e))?;
            let mut stored_tunnels: std::collections::HashMap<String, Vec<locus_kit::tunnel::Tunnel>> =
                std::collections::HashMap::new();
            for tunnel in &file.tunnels {
                let source_id = &drawer_id_by_record_id[&tunnel.from];
                let target_id = &drawer_id_by_record_id[&tunnel.to];
                if present.contains_key(&tunnel.from) {
                    if !stored_tunnels.contains_key(source_id) {
                        let tunnels = coordinator
                            .estate_for(handle)
                            .map_err(|e| VaultKitError::VerbError(format!("{e}")))?
                            .active_tunnels_from_sources(std::slice::from_ref(source_id))
                            .map_err(|e| locus_kit_failure("activeTunnels", e))?;
                        stored_tunnels.insert(source_id.clone(), tunnels);
                    }
                    let stored = stored_tunnels.get_mut(source_id).expect("inserted above");
                    if let Some(hit) = stored.iter().position(|t| {
                        t.target_drawer_id.as_deref() == Some(target_id.as_str())
                            && t.kind == tunnel.kind
                            && tunnel.label.as_ref().map_or(true, |label| &t.label == label)
                    }) {
                        stored.remove(hit);
                        report.tunnels_already_present += 1;
                        continue;
                    }
                }
                let empty = (String::new(), String::new());
                let names_of = |drawer_id: &String| {
                    parent_node_id_by_drawer_id
                        .get(drawer_id)
                        .and_then(|parent| node_names.get(parent))
                        .unwrap_or(&empty)
                };
                let (source_wing, source_room) = names_of(source_id);
                let (target_wing, target_room) = names_of(target_id);
                // Unlabeled tunnels get the same "source -> target"
                // fill-in the palace lane applies (I-5: non-empty body).
                let label = tunnel.label.clone().unwrap_or_else(|| {
                    format!("{source_wing}/{source_room} -> {target_wing}/{target_room}")
                });
                let mut frame = locus_kit::frames::TunnelCaptureFrame::new(
                    source_wing.as_str(),
                    source_room.as_str(),
                    target_wing.as_str(),
                    target_room.as_str(),
                    label,
                    ADDED_BY,
                );
                frame.source_drawer_id = Some(source_id.clone());
                frame.target_drawer_id = Some(target_id.clone());
                frame.kind = tunnel.kind;
                frame.origin_class = locus_kit::tunnel_operational::TunnelOriginClass::Imported;
                coordinator
                    .estate_for(handle)
                    .map_err(|e| VaultKitError::VerbError(format!("{e}")))?
                    .capture_tunnel(frame, now)
                    .map_err(|e| locus_kit_failure("capture", e))?;
                report.tunnels_created += 1;
            }
        }

        let this_call_drawer_ids: std::collections::HashSet<String> =
            drawer_id_by_record_id.values().cloned().collect();
        drop(coordinator);
        report.enqueued_for_encode = crate::enqueue_missing_drawers::enqueue_missing_drawers(
            &self.coordinator,
            handle,
            Some(&this_call_drawer_ids),
            now,
        )?;
        if report.enqueued_for_encode > 0 {
            lock_coordinator(&self.coordinator).request_retrain_if_resident(handle, now);
        }

        // Phase 8 — audit receipt in the established receipt shape plus
        // `seedSha256` over the exact input bytes, so any estate is
        // traceable to the seed file that built it. Key order is pinned
        // byte-identical across ports.
        report.seed_sha256 = sha256_hex(&data);
        let source = seed_path.display().to_string();
        let entry = format!(
            "{{\"operation\":\"json-import\",\"source\":{},\"seedName\":{},\
             \"drawersWritten\":{},\"drawersAlreadyPresent\":{},\
             \"factsWritten\":{},\"factsAlreadyPresent\":{},\
             \"tunnelsCreated\":{},\"tunnelsAlreadyPresent\":{},\
             \"subjectsProvided\":{},\"subjectsDebt\":{},\
             \"seedSha256\":\"{}\",\"occurredAt\":\"{}\"}}",
            json_string(&source),
            json_string(&report.seed_name),
            report.drawers_written,
            report.drawers_already_present,
            report.facts_written,
            report.facts_already_present,
            report.tunnels_created,
            report.tunnels_already_present,
            report.subjects_provided,
            report.subjects_debt,
            report.seed_sha256,
            crate::drawer_mapping::ms_to_iso8601(now),
        );
        self.write_receipt(&lock_coordinator(&self.coordinator), &entry, handle, now)?;

        eprintln!(
            "json-import: {} drawers ({} already present), {} facts, {} tunnels, {} enqueued for encode from seed {}",
            report.drawers_written,
            report.drawers_already_present,
            report.facts_written,
            report.tunnels_created,
            report.enqueued_for_encode,
            file.name
        );
        // Final 100% tick so the caller sees completion at the true total.
        if processed > 0 {
            if let Some(p) = &progress {
                p(processed, total);
            }
        }
        Ok(report)
    }
}
