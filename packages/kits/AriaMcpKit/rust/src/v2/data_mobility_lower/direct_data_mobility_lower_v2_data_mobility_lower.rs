//! `impl V2DataMobilityLower for DirectDataMobilityLower`.
//!
//! Over 150 lines: the trait impl is one impl block that cannot be split
//! without a logic edit.

use std::path::Path;

use locus_kit::drawer_operational::ContentKind;

use crate::interface_tools::{
    spawn_fact_vector_pass, start_reindex_signalling,
    classify_contents_in_parallel, normalized_fdc_code, normalized_qid,
    should_repair_fdc_anchor, FdcReclassifyMode,
    DEFAULT_LATTICE_CODE, FDC_RECALCED_DATA_VERSION_META_KEY,
};
use crate::v2::data_mobility::{
    V2DataMobilityAdmission, V2DataMobilityLower, V2DatasetFiled,
    V2DatasetQueryRequest, V2DatasetQueryResult, V2DatasetStatsRequest,
    V2DatasetStatsResult, V2DatasetSensitivity, V2FdcReclassifyChange,
    V2FdcReclassifyMode, V2FileDatasetRequest, V2JsonImportReport,
    V2ImportLowerError, V2ImportMode, V2JsonImportLowerError, V2JsonImportRequest, V2PalaceImportReport, V2PalaceImportRequest,
    V2ReclassifyFdcLowerError, V2ReclassifyFdcReport, V2ReclassifyFdcRequest, V2ReindexRequest,
    V2ReindexState, V2MaintenanceReport, V2VaultCandidate, V2VaultExportRequest,
    V2VaultExportResult, V2VaultImportRequest, V2VaultImportResult,
    V2VaultJobRequest, V2VaultJobResult, V2VaultReconcileImportReport, V2VaultReconcileLowerError,
    V2VaultReconcileRequest, V2VaultReconcileResult, V2VaultStatusRequest, V2VaultStatusResult,
};

use super::admit_served_drawers::admit_served_drawers;
use super::reindex_kit_lanes::reindex_kit_lanes;
use super::DirectDataMobilityLower;

impl V2DataMobilityLower for DirectDataMobilityLower<'_> {
    fn reindex(
        &self,
        admission: &V2DataMobilityAdmission,
        request: &V2ReindexRequest,
    ) -> Result<V2ReindexState, String> {
        if !["estate", "wing"].contains(&request.scope.as_str())
            || !["all", "dense"].contains(&request.lanes.as_str())
            || (request.scope == "wing") != request.wing_id.is_some() {
            return Err(format!("reindex scope {:?}, lanes {:?} or wing_id is not valid", request.scope, request.lanes));
        }
        let open = self.selected_open(admission)?;
        if request.scope == "estate" {
            let (started, first_enqueued) = std::sync::mpsc::channel();
            if start_reindex_signalling(open, admission.now_millis, Some(started)).is_ok() {
                // Disconnection (the sweep ended or never started) wakes this too.
                let _ = first_enqueued.recv();
            }
        }
        // While wing LSA is off the reindex builds no wing LSA: `all` is the
        // lexicon pass alone and `dense` has nothing to build, so it reports
        // completed without touching a wing. The receipt says the lane is
        // disabled (`lsa_lane`).
        let lanes = reindex_kit_lanes(&request.lanes, genius_locus_kit::scoped_lsa::WING_LSA_ENABLED);
        let report = if lanes.is_empty() {
            // Nothing to build is a completed rebuild (the derived `Default` reads
            // incomplete).
            genius_locus_kit::scoped_lsa::DerivedSignalRebuildReport { completed: true, ..Default::default() }
        } else {
            let ids: Vec<_> = self.maintenance_sources(open)?.into_iter().map(|drawer| drawer.id).collect();
            let wing = request.wing_id.map(|id| id.to_string());
            open.coord.lock().map_err(|_| "coordinator lock poisoned".to_owned())?.rebuild_derived_signals(&open.handle,
                Some(&ids), wing.as_deref(), &lanes, false, None, admission.now_millis)
                .map_err(|error| format!("rebuild_derived_signals: {error:?}"))?
        };
        let receipt = V2MaintenanceReport::from_rebuild(report, &request.scope, &request.lanes, "cycle");
        self.record_maintenance(open, &receipt);
        Ok(V2ReindexState::Rebuilt(receipt))
    }

    fn reclassify_fdc(
        &self,
        admission: &V2DataMobilityAdmission,
        request: &V2ReclassifyFdcRequest,
    ) -> Result<V2ReclassifyFdcReport, V2ReclassifyFdcLowerError> {
        let open = self.selected_open(admission)?;
        if request.mode == V2FdcReclassifyMode::Scorer {
            return self.reclassify_fdc_scorer(open, admission, request);
        }
        let apply = request.apply;
        // Convert from the v2 request enum to the shared FdcReclassifyMode.
        // Both enums carry identical semantics; they are separate types
        // (`FdcReclassifyMode` lives in `crate::interface_tools`), so this
        // lower converts between them.
        let mode = match request.mode {
            V2FdcReclassifyMode::SuspectOnly => FdcReclassifyMode::SuspectOnly,
            V2FdcReclassifyMode::All => FdcReclassifyMode::All,
            V2FdcReclassifyMode::Scorer => unreachable!("handled above"),
        };

        // FDC version strings from the pinned artifact bundle. Both methods
        // return `&'static str`; we own String in the report so convert here.
        let fdc_data_version = lattice_lib::Fdc::data_version().to_string();
        let fdc_recalculation_version = lattice_lib::Fdc::recalculation_version().to_string();

        // Read the stored estate floor before the scan.
        let prior_floor = open.store
            .get_meta(FDC_RECALCED_DATA_VERSION_META_KEY)
            .map_err(|error| format!("get_meta: {error:?}"))?;

        // Load all active, classifiable drawers. Dataset handles carry
        // structured JSON rather than free text — classifying them corrupts
        // their DatasetHandleContent payload.
        let drawers = {
            let coord = open.coord.lock().unwrap();
            coord.all_drawers(&open.handle).map_err(|error| format!("all_drawers: {error:?}"))?
        };
        let classifiable = drawers
            .into_iter()
            .filter(|d| {
                d.tombstoned_at.is_none()
                    && d.is_currently_believed()
                    && d.content_kind() != ContentKind::Dataset
                    && d.adjective_sensitivity().raw_value()
                        <= self.maximum_sensitivity.raw_value()
            });
        // Apply the limit cap before classification so the parallel pass
        // never classifies drawers that won't enter the candidate loop. The
        // limit counts served drawers: one whose read-under-grant audit
        // fails is skipped before it.
        let active = admit_served_drawers(open, self.grant, admission.now_millis, classifiable,
            request.limit.unwrap_or(usize::MAX)).map_err(|()| "coordinator lock poisoned".to_owned())?;

        // Phase A — PARALLEL classify. classify_contents_in_parallel returns
        // anchors in the same order as `active`, so the serial Phase B loop
        // below produces byte-identical output to a serial classify.
        let inputs: Vec<(&str, lattice_lib::FdcContentKind)> = active.iter().map(|d| {
            let kind = if d.content_kind() == ContentKind::Code {
                lattice_lib::FdcContentKind::Code
            } else {
                lattice_lib::FdcContentKind::Text
            };
            (d.content.as_str(), kind)
        }).collect();
        let anchors = classify_contents_in_parallel(&inputs);

        // Phase B — SERIAL, ORDERED scan and optional audited write.
        let mut scanned = 0u64;
        let mut empty_content = 0u64;
        let mut unchanged = 0u64;
        let mut candidate_count = 0u64;
        let mut applied_count = 0u64;
        let mut skipped_non_candidate_changes = 0u64;
        let mut unclassified_after = 0u64;
        let mut change_list: Vec<V2FdcReclassifyChange> = Vec::new();

        for (index, drawer) in active.iter().enumerate() {
            scanned += 1;
            if drawer.content.trim().is_empty() {
                empty_content += 1;
            }

            let old_code = normalized_fdc_code(&drawer.udc_code);
            let old_qid = normalized_qid(drawer.wikidata_qid.as_deref());
            let anchor = &anchors[index];
            let new_code = normalized_fdc_code(&anchor.code);
            let new_qid = normalized_qid(anchor.wikidata_qid.as_deref());

            if old_code == new_code && old_qid == new_qid {
                unchanged += 1;
                continue;
            }
            if !should_repair_fdc_anchor(mode, &old_code, old_qid.as_deref(), &new_code, new_qid.as_deref()) {
                skipped_non_candidate_changes += 1;
                continue;
            }

            candidate_count += 1;
            if new_code == DEFAULT_LATTICE_CODE {
                unclassified_after += 1;
            }
            if change_list.len() < 25 {
                change_list.push(V2FdcReclassifyChange {
                    id: drawer.id.clone(),
                    old_code: old_code.clone(),
                    new_code: new_code.clone(),
                    old_qid: old_qid.clone(),
                    new_qid: new_qid.clone(),
                    result_id: None, source_revision_digest: None,
                    raw_score: None, package_id: None, policy_profile_id: None,
                });
            }

            if apply {
                // Repair only the primary udc_code and wikidata_qid from
                // the re-lookup. udc_facets and wikidata_qids_secondary are
                // carried forward unchanged — FDC re-lookup has no opinion on
                // secondary classification, so a reclassify apply must not
                // silently wipe facets or secondary QIDs a human or the
                // enrichment daemon attached. Per the `moot_reclassify_fdc` Output of ARIA_MCP_INTERFACE.
                let new_anchor = locus_kit::estate_types::LatticeAnchor::new(
                    new_code,
                    drawer.udc_facets.clone(),
                    new_qid,
                    drawer.wikidata_qids_secondary.clone(),
                );
                let coord = open.coord.lock().unwrap();
                // reanchor_anchor_at (not the generic reanchor_at) so the audit event
                // names this tool as the actor with a tool-specific reason string
                // ("FDC reclassified via moot_reclassify_fdc"). The generic
                // coord.reanchor_at path stamps the estate owner and a generic reason,
                // misattributing this automated repair in the audit trail.
                coord.reanchor_anchor_at(
                    &open.handle,
                    &drawer.id,
                    new_anchor,
                    self.registry.server_identity.as_str(),
                    "FDC reclassified via moot_reclassify_fdc",
                    admission.now_millis,
                ).map_err(|error| format!("reanchor_anchor: {error:?}"))?;
                applied_count += 1;
            }
        }

        // Floor stamp: only case 1 writes the key. Cases 2–5 leave the stored
        // floor untouched. Selection order matches the floor_stamp strings in the `moot_reclassify_fdc` Output of ARIA_MCP_INTERFACE.
        let mut floor_after = prior_floor.clone();
        let floor_stamp = if apply
            && mode == FdcReclassifyMode::All
            && request.limit.is_none()
            && skipped_non_candidate_changes == 0
        {
            open.coord.lock().unwrap()
                .stamp_fdc_recalculation_floor(&open.handle, &fdc_recalculation_version)
                .map_err(|error| format!("stamp_fdc_recalculation_floor: {error:?}"))?;
            floor_after = Some(fdc_recalculation_version.clone());
            "stamped".to_owned()
        } else if !apply {
            "dry-run".to_owned()
        } else if request.limit.is_some() {
            "skipped: limited run cannot update estate-wide floor".to_owned()
        } else if mode != FdcReclassifyMode::All {
            "skipped: mode=all is required for an estate-wide floor".to_owned()
        } else {
            "skipped: changed non-suspect anchors remain".to_owned()
        };

        let changes_omitted = candidate_count.saturating_sub(change_list.len() as u64);
        Ok(V2ReclassifyFdcReport {
            applied: apply,
            mode: mode.as_str().to_owned(),
            estate_id: open.estate_id,
            estate_name: open.estate_name.clone(),
            fdc_data_version,
            fdc_recalculation_version,
            // Carry the request limit so the compact-text builder can emit
            // " (limit N)" on the "scanned:" line.
            limit: request.limit.map(|l| l as u64),
            scanned,
            unchanged,
            empty_content,
            candidates: candidate_count,
            updated: applied_count,
            would_update: if apply { 0 } else { candidate_count },
            unclassified_after,
            skipped_non_candidate_changes,
            floor_stamp,
            estate_recalced_data_version_before: prior_floor,
            estate_recalced_data_version_after: floor_after,
            changes: change_list,
            changes_omitted,
        })
    }

    fn palace_import(
        &self,
        admission: &V2DataMobilityAdmission,
        request: &V2PalaceImportRequest,
    ) -> Result<V2PalaceImportReport, V2ImportLowerError> {
        use V2ImportLowerError::Unavailable;
        if !["cycle", "now"].contains(&request.topics.as_str()) { return Err(Unavailable(topics_refused(&request.topics))); }
        let open = self.selected_open(admission).map_err(Unavailable)?;
        let mode = match request.mode.unwrap_or(V2ImportMode::Foreground) {
            V2ImportMode::Foreground => genius_locus_kit::EncodeSpeed::Foreground,
            V2ImportMode::Background => genius_locus_kit::EncodeSpeed::Background,
        };
        let before: std::collections::BTreeMap<_, _> = self.maintenance_sources(open).map_err(Unavailable)?.into_iter()
            .map(|drawer| (drawer.id, (drawer.content, drawer.parent_node_id, drawer.adjective_bitmap, drawer.operational_bitmap, drawer.subject))).collect();
        let receipt = {
            let mut bridge = vault_kit::palace_bridge::PalaceBridge::new(std::sync::Arc::clone(&open.coord));
            bridge.import_palace(Path::new(&request.palace_path), &open.handle, admission.now_millis, None, mode)
                .map_err(|error| super::vault_import_lower_error(&error, error.to_string()))?
        };
        spawn_fact_vector_pass(&open.coord, &open.handle, admission.now_millis);
        let changed = self.maintenance_sources(open).map_err(|_| "maintenance source read failed".to_string())
            .map(|drawers| drawers.into_iter().filter(|drawer|
                before.get(&drawer.id) != Some(&(drawer.content.clone(), drawer.parent_node_id.clone(), drawer.adjective_bitmap, drawer.operational_bitmap, drawer.subject.clone())))
            .map(|drawer| drawer.id).collect());
        let maintenance = self.rebuild_import(open, changed, &request.topics, admission.now_millis);
        let tally = |value: usize, field: &str| to_u64(value, field).map_err(Unavailable);
        Ok(V2PalaceImportReport {
            drawers_written: tally(receipt.drawers_written, "drawers_written")?,
            drawers_updated: tally(receipt.drawers_updated, "drawers_updated")?,
            drawers_skipped_unchanged: tally(receipt.drawers_skipped_unchanged, "drawers_skipped_unchanged")?,
            drawers_skipped_tombstoned: tally(receipt.drawers_skipped_tombstoned, "drawers_skipped_tombstoned")?,
            drawers_skipped_partial_write: tally(receipt.drawers_skipped_partial_write, "drawers_skipped_partial_write")?,
            tunnels_created: tally(receipt.tunnels_created, "tunnels_created")?,
            items_skipped: tally(receipt.items_skipped, "items_skipped")?,
            fdc_classified: tally(receipt.fdc_classified, "fdc_classified")?,
            fdc_unclassified: tally(receipt.fdc_unclassified, "fdc_unclassified")?,
            fields_dropped: receipt.fields_dropped.into_iter()
                .map(|(field, count)| tally(count, "fields_dropped").map(|count| (field, count)))
                .collect::<Result<_, _>>()?,
            maintenance: Some(maintenance),
            enqueued_for_encode: tally(receipt.enqueued_for_encode, "enqueued_for_encode")?,
        })
    }

    fn json_import(
        &self,
        admission: &V2DataMobilityAdmission,
        request: &V2JsonImportRequest,
    ) -> Result<V2JsonImportReport, V2JsonImportLowerError> {
        use V2JsonImportLowerError::Unavailable;
        if !["cycle", "now"].contains(&request.topics.as_str()) { return Err(Unavailable(topics_refused(&request.topics))); }
        let open = self.selected_open(admission).map_err(Unavailable)?;
        let receipt = {
            let mut bridge = vault_kit::json_import_bridge::JsonImportBridge::new(std::sync::Arc::clone(&open.coord));
            bridge.import_seed(
                Path::new(&request.path), &open.handle, None, admission.now_millis, None,
                genius_locus_kit::EncodeSpeed::Foreground,
            ).map_err(super::json_import_lower_error::json_import_lower_error)?
        };
        let imported: std::collections::BTreeSet<_> = receipt.drawer_id_by_record_id.values().cloned().collect();
        let ids = self.maintenance_sources(open).map_err(|_| "maintenance source read failed".to_string())
            .map(|drawers| drawers.into_iter().filter(|drawer| imported.contains(&drawer.id)).map(|drawer| drawer.id).collect());
        let maintenance = self.rebuild_import(open, ids, &request.topics, admission.now_millis);
        let id_map = receipt.drawer_id_by_record_id.into_iter()
            .map(|(record_id, drawer_id)| {
                uuid::Uuid::parse_str(&drawer_id).map(|drawer_id| (record_id, drawer_id))
            })
            .collect::<Result<_, _>>()
            .map_err(|error| Unavailable(format!("id map holds a drawer id that is not a UUID: {error}")))?;
        Ok(V2JsonImportReport {
            seed_name: receipt.seed_name,
            drawers_written: to_u64(receipt.drawers_written, "drawers_written").map_err(Unavailable)?,
            facts_written: to_u64(receipt.facts_written, "facts_written").map_err(Unavailable)?,
            tunnels_created: to_u64(receipt.tunnels_created, "tunnels_created").map_err(Unavailable)?,
            enqueued_for_encode: to_u64(receipt.enqueued_for_encode, "enqueued_for_encode").map_err(Unavailable)?,
            subjects_provided: to_u64(receipt.subjects_provided, "subjects_provided").map_err(Unavailable)?,
            subjects_debt: to_u64(receipt.subjects_debt, "subjects_debt").map_err(Unavailable)?,
            seed_sha256: receipt.seed_sha256,
            id_map: Some(id_map), maintenance: Some(maintenance),
        })
    }

    fn file_dataset(
        &self,
        admission: &V2DataMobilityAdmission,
        request: &V2FileDatasetRequest,
    ) -> Result<V2DatasetFiled, String> {
        let open = self.selected_open(admission)?;
        let sensitivity_raw = match request.sensitivity.unwrap_or(V2DatasetSensitivity::Normal) {
            V2DatasetSensitivity::Normal => 0,
            V2DatasetSensitivity::Elevated => 16,
            V2DatasetSensitivity::Restricted => 32,
            V2DatasetSensitivity::Secret => 48,
        };
        let snapshot = crate::dataset_tools::file_dataset_snapshot(open, crate::dataset_tools::DatasetFileInput {
            name: &request.name,
            location: &request.location,
            columns: request.columns.as_deref(),
            rows: request.rows.as_deref(),
            csv_path: request.csv_path.as_deref(),
            wing: request.wing.as_deref(),
            sensitivity_raw,
            now_millis: admission.now_millis,
        }).map_err(|error| format!("file_dataset_snapshot: {error}"))?;
        Ok(V2DatasetFiled {
            dataset_id: snapshot.dataset_id,
            handle_memory_id: handle_memory_id(&snapshot.handle_memory_id)?,
            name: snapshot.name,
            location: snapshot.location,
            wing: snapshot.wing,
            columns: to_u64(snapshot.columns, "columns")?,
            rows: to_u64(snapshot.rows, "rows")?,
            source: snapshot.source,
            sensitivity: snapshot.sensitivity,
            signatures: snapshot.signatures,
        })
    }

    fn dataset_query(
        &self,
        admission: &V2DataMobilityAdmission,
        request: &V2DatasetQueryRequest,
    ) -> Result<V2DatasetQueryResult, String> {
        let open = self.selected_open(admission)?;
        let snapshot = crate::dataset_tools::dataset_query_snapshot(
            open,
            request.dataset_id,
            request.where_clause.as_ref(),
            request.order_by.as_deref(),
            request.limit,
            request.columns.as_deref(),
        ).map_err(|error| format!("dataset_query_snapshot: {error}"))?;
        Ok(V2DatasetQueryResult {
            dataset_id: snapshot.dataset_id,
            handle_memory_id: handle_memory_id(&snapshot.handle_memory_id)?,
            state: snapshot.state,
            sensitivity: snapshot.sensitivity,
            rows_returned: to_u64(snapshot.rows_returned, "rows_returned")?,
            limit: to_u64(snapshot.limit, "limit")?,
            rows: snapshot.rows,
            columns: snapshot.columns,
            handle_row_count: snapshot.handle_row_count.map(|count| to_u64(count, "handle_row_count")).transpose()?,
        })
    }

    fn dataset_stats(
        &self,
        admission: &V2DataMobilityAdmission,
        request: &V2DatasetStatsRequest,
    ) -> Result<V2DatasetStatsResult, String> {
        let open = self.selected_open(admission)?;
        let snapshot = crate::dataset_tools::dataset_stats_snapshot(
            open, request.dataset_id, request.column.as_deref(),
        ).map_err(|error| format!("dataset_stats_snapshot: {error}"))?;
        Ok(V2DatasetStatsResult {
            dataset_id: snapshot.dataset_id,
            handle_memory_id: handle_memory_id(&snapshot.handle_memory_id)?,
            stats: snapshot.stats.into_iter().map(|(column, stat)| Ok((column, crate::v2::data_mobility::V2DatasetColumnStats {
                count: to_u64(stat.count, "count")?,
                distinct_count: to_u64(stat.distinct_count, "distinct_count")?,
                null_count: to_u64(stat.null_count, "null_count")?,
                min: stat.min,
                max: stat.max,
            }))).collect::<Result<_, String>>()?,
        })
    }

    fn vault_export(
        &self,
        _: &V2DataMobilityAdmission,
        _: &V2VaultExportRequest,
    ) -> Result<V2VaultExportResult, String> {
        // Unreachable: SelectedVaultMobilityLower overrides vault_export.
        Err("vault_export runs in the surface lower".to_owned())
    }

    fn vault_import(
        &self,
        _: &V2DataMobilityAdmission,
        _: &V2VaultImportRequest,
    ) -> Result<V2VaultImportResult, V2ImportLowerError> {
        // Unreachable: SelectedVaultMobilityLower overrides vault_import.
        Err(V2ImportLowerError::Unavailable("vault_import runs in the surface lower".to_owned()))
    }

    fn vault_status(
        &self,
        admission: &V2DataMobilityAdmission,
        request: &V2VaultStatusRequest,
    ) -> Result<V2VaultStatusResult, String> {
        self.selected_open(admission)?;
        let snapshot = crate::vault_tools::vault_status_snapshot(Path::new(&request.vault_path))
            .map_err(|error| format!("vault_status_snapshot: {error}"))?;
        Ok(V2VaultStatusResult {
            manifest_present: snapshot.manifest_present,
            path: snapshot.path,
            last_export: snapshot.last_export,
            note_count: snapshot.note_count,
        })
    }

    fn vault_reconcile(
        &self,
        admission: &V2DataMobilityAdmission,
        request: &V2VaultReconcileRequest,
    ) -> Result<V2VaultReconcileResult, V2VaultReconcileLowerError> {
        let open = self.selected_open(admission)
            .map_err(V2VaultReconcileLowerError::Unavailable)?;
        let snapshot = crate::vault_tools::vault_reconcile_snapshot(
            open,
            Path::new(&request.vault_path),
            request.apply.unwrap_or(false),
            admission.now_millis,
        )
        .map_err(|error| V2VaultReconcileLowerError::Unavailable(format!("vault_reconcile_snapshot: {error}")))?
        .ok_or(V2VaultReconcileLowerError::ManifestMissing)?;
        let count = |value: usize| to_u64(value, "reconcile import report count").map_err(V2VaultReconcileLowerError::Unavailable);
        let import_report = match snapshot.import_report {
            Some(report) => Some(V2VaultReconcileImportReport {
                drawers_written: count(report.drawers_written)?,
                drawers_updated: count(report.drawers_updated)?,
                items_skipped: count(report.items_skipped)?,
                tunnels_created: count(report.tunnels_created)?,
                fdc_classified: count(report.fdc_classified)?,
                fdc_unclassified: count(report.fdc_unclassified)?,
                drawers_skipped_unchanged: count(report.drawers_skipped_unchanged)?,
                drawers_skipped_tombstoned: count(report.drawers_skipped_tombstoned)?,
            }),
            None => None,
        };
        Ok(V2VaultReconcileResult {
            added: snapshot.added,
            modified: snapshot.modified,
            deleted: snapshot.deleted,
            missing: snapshot.missing,
            import_set_count: snapshot.import_set_count,
            candidate_count: snapshot.candidate_count,
            missing_count: snapshot.missing_count,
            applied: snapshot.applied,
            candidates: snapshot.candidates.into_iter().map(|candidate| V2VaultCandidate {
                stable_source_key: candidate.stable_source_key,
                vault_path: candidate.vault_path,
                sha256: candidate.sha256,
            }).collect(),
            import_report,
        })
    }

    fn vault_job(
        &self,
        _: &V2DataMobilityAdmission,
        _: &V2VaultJobRequest,
    ) -> Result<V2VaultJobResult, String> {
        // Unreachable: SelectedVaultMobilityLower overrides vault_job.
        Err("vault_job runs in the surface lower".to_owned())
    }
}

/// `value` as a `u64`, or the cause naming `field` when it is out of range.
fn to_u64<T: TryInto<u64>>(value: T, field: &str) -> Result<u64, String> {
    value.try_into().map_err(|_| format!("{field} out of u64 range"))
}

/// A snapshot's handle memory id as a UUID, or the parse failure as the cause.
fn handle_memory_id(text: &str) -> Result<uuid::Uuid, String> {
    uuid::Uuid::parse_str(text).map_err(|error| format!("handle_memory_id: {error}"))
}

/// The cause for an import whose `topics` is neither `cycle` nor `now`.
fn topics_refused(topics: &str) -> String {
    format!("import topics {topics:?} is not cycle or now")
}
