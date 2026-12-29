// Over the 150-line limit: this file is the one method `import_palace`.
// Cutting it means restructuring its logic, which a conversion does not do.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EncodeSpeed;
use locus_kit::frames::CaptureFrame;
use rusqlite::OpenFlags;

use super::chroma_frame_inputs::ChromaFrameInputs;
use super::estate_snapshot::EstateSnapshot;
use super::kg_anchors::KgAnchors;
use super::kg_entity_row::KgEntityRow;
use super::kg_triple_row::KgTripleRow;
use super::kg_triple_signature::kg_triple_signature;
use super::legacy_kg_signatures::legacy_kg_signatures;
use super::{dedup_anchor, PalaceBridge};
use crate::drawer_mapping::{discipline_violation_reason, ms_to_iso8601};
use crate::error::{open_refusal, verb_dispatch_failure, VaultKitError};
use crate::json_string::json_string;
use crate::lock_coordinator::lock_coordinator;
use crate::mem_palace_chroma_adapter::{
    metadata_rows, metadata_segment_id, MemPalaceImportBudget, CHROMA_RELATIVE_PATH,
    KNOWLEDGE_GRAPH_RELATIVE_PATH,
};
use crate::vault_bridge::ImportReport;

/// ChromaDB drawer collection name (matches MemPalaceChromaAdapter default).
const DRAWERS_COLLECTION: &str = "mempalace_drawers";

const CLOSETS_COLLECTION: &str = "mempalace_closets";

impl PalaceBridge {
    pub fn import_palace(
        &mut self,
        palace_root: &Path,
        handle: &EstateHandle,
        now: i64,
        progress: Option<&crate::vault_adapter::VaultProgress<'_>>,
        mode: EncodeSpeed,
    ) -> Result<ImportReport, VaultKitError> {
        let mut budget = MemPalaceImportBudget::new(self.limits);
        let tunnel_records = self.read_tunnel_records(palace_root, &mut budget)?;
        let tunnel_source_wings: HashSet<String> =
            tunnel_records.iter().map(|r| r.source.wing.clone()).collect();

        let mut chroma_rows: Vec<(String, HashMap<String, String>)> = Vec::new();
        let chroma_path = palace_root.join(CHROMA_RELATIVE_PATH);
        if chroma_path.exists() {
            let mut conn = persistence_kit::sqlite_open_v2(&chroma_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(open_refusal)?
                .map_err(|e| VaultKitError::AdapterError(format!("chroma.sqlite3: {e}")))?;
            budget.install_progress_guard(&mut conn)?;
            for collection in &[DRAWERS_COLLECTION, CLOSETS_COLLECTION] {
                if let Some(seg_id) = metadata_segment_id(&conn, collection, &mut budget)? {
                    chroma_rows.extend(metadata_rows(&conn, &seg_id, &mut budget)?);
                }
            }
        }
        let total = chroma_rows.len();

        let mut coordinator = lock_coordinator(&self.coordinator);
        let (
            existing_lineage_ids,
            existing_wings,
            existing_content_by_lineage,
            existing_drawer_id_by_lineage,
        ) = self.existing_drawer_state(&coordinator, handle, now)?;
        let existing_sensitivity = self.existing_sensitivity_by_lineage(&coordinator, handle, now)?;
        let existing_exportability = self.existing_exportability_by_lineage(&coordinator, handle, now)?;
        let tombstoned_lineage_ids = self.existing_tombstoned_lineage_ids(&coordinator, handle, now)?;
        let combined_wings: HashSet<String> =
            existing_wings.union(&tunnel_source_wings).cloned().collect();
        let mut existing_tunnel_sigs = self.existing_tunnel_signatures(&coordinator, handle, &combined_wings)?;
        let snapshot = EstateSnapshot {
            existing_lineage_ids: &existing_lineage_ids,
            existing_sensitivity: &existing_sensitivity,
            tombstoned_lineage_ids: &tombstoned_lineage_ids,
            existing_content_by_lineage: &existing_content_by_lineage,
            existing_exportability: &existing_exportability,
            existing_drawer_id_by_lineage: &existing_drawer_id_by_lineage,
        };

        coordinator.set_encode_speed(handle, mode);

        let mut report = ImportReport::default();
        let mut ids: HashSet<String> = HashSet::new();
        let mut processed: usize = 0;

        let mut batch_frames: Vec<(CaptureFrame, bool)> = Vec::new();
        for (embedding_id, metadata) in &chroma_rows {
            if let Some((frame, is_update)) = self.build_chroma_frame(
                ChromaFrameInputs {
                    embedding_id,
                    metadata,
                    now,
                    report: &mut report,
                    present_ids: &mut ids,
                },
                &snapshot,
            ) {
                batch_frames.push((frame, is_update));
            }
        }
        if !batch_frames.is_empty() {
            let mut record_commit = |is_update: bool, report: &mut ImportReport| {
                if is_update { report.drawers_updated += 1; } else { report.drawers_written += 1; }
                report.fdc_unclassified += 1;
                processed += 1;
                if processed % 10 == 0 { if let Some(p) = &progress { p(processed, total); } }
            };
            for window in batch_frames.chunks(crate::import_policy::BULK_WINDOW) {
                let frames: Vec<CaptureFrame> =
                    window.iter().map(|(f, _)| f.clone()).collect();
                match coordinator.capture_batch(handle, frames, now) {
                    Ok(drawers) => {
                        ids.extend(drawers.into_iter().map(|d| d.id));
                        for (_, is_update) in window {
                            record_commit(*is_update, &mut report);
                        }
                    }
                    Err(e) if discipline_violation_reason(&e).is_some() => {
                        for (frame, is_update) in window {
                            match coordinator.capture_batch(handle, vec![frame.clone()], now) {
                                Ok(drawers) => {
                                    ids.extend(drawers.into_iter().map(|d| d.id));
                                    record_commit(*is_update, &mut report);
                                }
                                Err(e) if discipline_violation_reason(&e).is_some() => {
                                    if *is_update {
                                        report.drawers_skipped_partial_write += 1;
                                    } else {
                                        report.items_skipped += 1;
                                    }
                                }
                                Err(e) => return Err(verb_dispatch_failure(e)),
                            }
                        }
                    }
                    Err(e) => return Err(verb_dispatch_failure(e)),
                }
            }
        }

        for record in &tunnel_records {
            self.import_tunnel_record(&coordinator, record, handle, &mut existing_tunnel_sigs, now, &mut report)?;
        }

        let kg_path = palace_root.join(KNOWLEDGE_GRAPH_RELATIVE_PATH);
        if kg_path.exists() {
            let mut conn = persistence_kit::sqlite_open_v2(&kg_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(open_refusal)?
                .map_err(|e| VaultKitError::AdapterError(format!("knowledge_graph.sqlite3: {e}")))?;
            budget.install_progress_guard(&mut conn)?;

            // KG entities: each entity becomes a drawer in knowledge_graph/entities.
            {
                let mut stmt = conn
                    .prepare(
                        "SELECT id, name, type, properties, created_at FROM entities ORDER BY id",
                    )
                    .map_err(|e| budget.map_sql_error("prepare entities", e))?;
                let rows = stmt
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, Option<String>>(0)?,
                            row.get::<_, Option<String>>(1)?,
                            row.get::<_, Option<String>>(4)?,
                        ))
                    })
                    .map_err(|e| budget.map_sql_error("entities query", e))?;
                for row in rows {
                    let (id, name, created_at) =
                        row.map_err(|e| budget.map_sql_error("read entity row", e))?;
                    budget.charge_row(
                        id.as_ref().map_or(0, String::len)
                            + name.as_ref().map_or(0, String::len)
                            + created_at.as_ref().map_or(0, String::len),
                    )?;
                    // An empty or NULL id has no identity to key a lineage on.
                    let Some(id) = id.filter(|id| !id.is_empty()) else {
                        report.items_skipped += 1;
                        continue;
                    };
                    ids.extend(self.import_kg_entity(
                        &coordinator,
                        KgEntityRow {
                            id: &id,
                            name: name.as_deref().unwrap_or(""),
                            created_at: created_at.as_deref(),
                        },
                        handle,
                        &snapshot,
                        now,
                        &mut report,
                    )?);
                }
            }

            let (post_import_lineage_ids, _, _, _) =
                self.existing_drawer_state(&coordinator, handle, now)?;
            let existing_kg_facts = coordinator
                .recall_kg_facts(handle)
                .map_err(verb_dispatch_failure)?;
            let mut existing_kg_signatures: HashSet<String> = existing_kg_facts
                .iter()
                .map(|f| kg_triple_signature(&f.subject, &f.predicate, &f.object, dedup_anchor(f)))
                .collect();
            let legacy_kg_signatures = legacy_kg_signatures(&existing_kg_facts);

            // KG triples: each triple becomes a KGFact. Temporal validity
            // (valid_from, valid_to, confidence) encoded as additional KGFacts.
            {
                let mut stmt = conn
                    .prepare(
                        "SELECT id, subject, predicate, object, valid_from, valid_to, \
                         CAST(confidence AS TEXT), source_drawer_id \
                         FROM triples ORDER BY id",
                    )
                    .map_err(|e| budget.map_sql_error("prepare triples", e))?;
                let rows = stmt
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, Option<String>>(0)?,
                            row.get::<_, Option<String>>(1)?,
                            row.get::<_, Option<String>>(2)?,
                            row.get::<_, Option<String>>(3)?,
                            row.get::<_, Option<String>>(4)?,
                            row.get::<_, Option<String>>(5)?,
                            row.get::<_, Option<String>>(6)?,
                            row.get::<_, Option<String>>(7)?,
                        ))
                    })
                    .map_err(|e| budget.map_sql_error("triples query", e))?;
                for row in rows {
                    let (id, subject, predicate, object, valid_from, valid_to, conf, src_drawer) =
                        row.map_err(|e| budget.map_sql_error("read triple row", e))?;
                    budget.charge_row(
                        id.as_ref().map_or(0, String::len)
                            + subject.as_ref().map_or(0, String::len)
                            + predicate.as_ref().map_or(0, String::len)
                            + object.as_ref().map_or(0, String::len)
                            + valid_from.as_ref().map_or(0, String::len)
                            + valid_to.as_ref().map_or(0, String::len)
                            + conf.as_ref().map_or(0, String::len)
                            + src_drawer.as_ref().map_or(0, String::len),
                    )?;
                    let Some(id) = id.filter(|id| !id.is_empty()) else {
                        report.items_skipped += 1;
                        continue;
                    };
                    self.import_kg_triple(
                        &coordinator,
                        KgTripleRow {
                            id: &id,
                            subject: subject.as_deref().unwrap_or(""),
                            predicate: predicate.as_deref().unwrap_or(""),
                            object: object.as_deref().unwrap_or(""),
                            valid_from: valid_from.as_deref(),
                            valid_to: valid_to.as_deref(),
                            confidence_text: conf.as_deref(),
                            source_drawer_id: src_drawer.as_deref().unwrap_or(""),
                        },
                        handle,
                        &KgAnchors {
                            tombstoned_lineage_ids: &tombstoned_lineage_ids,
                            post_import_lineage_ids: &post_import_lineage_ids,
                            legacy_kg_signatures: &legacy_kg_signatures,
                        },
                        &mut existing_kg_signatures,
                        now,
                        &mut report,
                    )?;
                }
            }
        }

        drop(coordinator);
        report.enqueued_for_encode =
            crate::enqueue_missing_drawers::enqueue_missing_drawers(&self.coordinator, handle, Some(&ids), now)?;
        if report.enqueued_for_encode > 0 {
            lock_coordinator(&self.coordinator).request_retrain_if_resident(handle, now);
        }

        let source = palace_root.display().to_string();
        let entry = format!(
            "{{\"operation\":\"palace-bridge-import\",\"source\":{},\
             \"drawersWritten\":{},\"drawersUpdated\":{},\"itemsSkipped\":{},\
             \"tunnelsCreated\":{},\"drawersSkippedPartialWrite\":{},\"occurredAt\":\"{}\"}}",
            json_string(&source),
            report.drawers_written,
            report.drawers_updated,
            report.items_skipped,
            report.tunnels_created,
            report.drawers_skipped_partial_write,
            ms_to_iso8601(now),
        );
        self.write_receipt(&lock_coordinator(&self.coordinator), &entry, handle, now)?;
        if processed > 0 { if let Some(p) = &progress { p(processed, total); } }
        Ok(report)
    }
}
