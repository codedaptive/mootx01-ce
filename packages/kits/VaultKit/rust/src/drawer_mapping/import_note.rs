// Past the 150-line limit: `import_note` is one method kept whole, since
// splitting it would need a new helper signature (a logic edit).

use super::build_node_name_map::build_node_name_map;
use super::non_empty::non_empty;
use super::{discipline_violation_reason, imported_actor, DrawerMapping, ImportOutcome};
use crate::error::{verb_dispatch_failure, locus_kit_failure, VaultKitError};
use crate::note_ir::NoteIR;
use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle, intake::WriteMode};
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    frames::TunnelCaptureFrame,
    tunnel_operational::{TunnelKind, TunnelOriginClass},
};
use uuid::Uuid;

impl DrawerMapping {
    // MARK: - Import: IR → estate via the capture seam

    /// Import one note: build a `CaptureFrame`, capture the drawer through the
    /// GLK verb surface, then create the note's `.references` tunnels (de-
    /// duplicated against `existing_tunnel_signatures` so a re-import adds no
    /// duplicates). The set holds each signature's UTF-8 bytes, matching Swift.
    ///
    /// `now` is passed by the caller so this function is deterministic.
    ///
    /// `coordinator` is `&mut` because `capture_with_mode` (WriteMode::Regular)
    /// mounts and feeds the per-estate encode queue, which requires mutable access.
    /// Import routes through `capture_with_mode` so the drawer is enqueued for
    /// BM25/vector encoding; a row-only `capture` would leave those lanes dark.
    ///
    /// ## Content-idempotent matching
    ///
    /// When the note's lineage has an active drawer with byte-identical content
    /// AND no sensitivity upgrade is requested, returns `SkippedUnchanged` —
    /// no supersession, no UUID rotation. Only supersedes when body content or
    /// sensitivity tier actually changed. A sensitivity UPGRADE (incoming tier
    /// strictly higher than stored tier) is a meaningful change and bypasses the
    /// idempotent guard. `existing_content_by_lineage` is the `lineage_id →
    /// content` map built by the caller from the active-drawer snapshot.
    ///
    /// ## Tombstone-aware matching
    ///
    /// When the note's lineage appears in `tombstoned_lineage_ids` (erased/withdrawn),
    /// returns `SkippedTombstoned`. The tombstone is respected; the note is NOT
    /// resurrected.
    pub fn import_note(
        &self,
        note: &NoteIR,
        coordinator: &mut EstateCoordinator,
        handle: &EstateHandle,
        existing_lineage_ids: &std::collections::HashSet<Uuid>,
        existing_sensitivity_by_lineage: &std::collections::HashMap<Uuid, AdjectiveSensitivity>,
        tombstoned_lineage_ids: &std::collections::HashSet<Uuid>,
        existing_content_by_lineage: &std::collections::HashMap<Uuid, String>,
        existing_stable_source_key_by_lineage: &std::collections::HashMap<Uuid, String>,
        existing_tunnel_signatures: &mut std::collections::HashSet<Vec<u8>>,
        now: i64,
    ) -> Result<ImportOutcome, VaultKitError> {
        let content = note.flattened_body();
        // I-5: empty content cannot be captured. Skip rather than emit a frame
        // the substrate will reject.
        if content.is_empty() {
            return Ok(ImportOutcome::Skipped {
                reason: "empty content (I-5: content must be non-empty)".to_owned(),
            });
        }

        let (mut frame, classified) = self.make_capture_frame(note, &content);

        // Security: moot_id lineage-hijack guard. Mirrors the path-identity
        // discriminator in build_note_frame — see that function for the full
        // rationale and the guard's boundary. Fires when (1) the claimed UUID
        // targets an existing lineage, (2) the note's vault path is FOREIGN to
        // the claimed lineage (path does not match the export path recorded for
        // that lineage; FNV fallback when no export path is recorded), AND
        // (3) the incoming body DIFFERS (trimmed) from what the estate has for
        // that lineage. Condition 3 allows sensitivity-only upgrades on
        // unchanged content. Content is compared after trimming because the file
        // parser may produce trailing whitespace the capture path strips.
        let fnv_lineage = Self::lineage_id(note.stable_source_key.as_str());
        if let Some(claimed_id) = frame.lineage_id {
            let content_differs = existing_content_by_lineage
                .get(&claimed_id)
                .map(|ec| ec.trim() != content.trim())
                // No existing entry for this lineage → genuinely new lineage,
                // not a content-replacement hijack: allow the claim.
                .unwrap_or(false);
            if existing_lineage_ids.contains(&claimed_id) && content_differs {
                // Determine whether the note's vault path is foreign to the claimed
                // lineage. Primary check: path-identity against the recorded export
                // path. Fallback: FNV check when no export path is recorded.
                let is_path_foreign = match existing_stable_source_key_by_lineage.get(&claimed_id) {
                    Some(recorded_key) => recorded_key.as_str() != note.stable_source_key.as_str(),
                    None => claimed_id != fnv_lineage,
                };
                if is_path_foreign {
                    frame.lineage_id = Some(fnv_lineage);
                }
            }
        }

        let lineage = frame.lineage_id.unwrap_or(fnv_lineage);

        // TOMBSTONE-AWARE: if this lineage was previously erased (withdrawn),
        // do not resurrect it. The tombstone check runs BEFORE the active-lineage
        // check so a lineage that was active and then erased between import runs
        // does not fall through to supersession.
        if tombstoned_lineage_ids.contains(&lineage) {
            return Ok(ImportOutcome::SkippedTombstoned);
        }

        let is_update = existing_lineage_ids.contains(&lineage);

        // CONTENT-IDEMPOTENT: when the lineage already has an active drawer with
        // byte-identical content AND no sensitivity upgrade requested, skip —
        // no supersession, no UUID rotation. Only supersede when something
        // actually changed.
        //
        // Sensitivity exception: if the incoming note requests a HIGHER tier
        // than the stored tier, the upgrade is meaningful and must proceed even
        // when body content is identical (e.g. a note re-tagged `sensitivity:
        // secret` after it was originally captured as `.normal`). A LOWER
        // incoming tier is not meaningful because the floor (applied below)
        // would hold the tier at the existing level regardless.
        // Raw-value ordering: normal=0 < elevated=16 < restricted=32 < secret=48.
        let is_sensitivity_upgrade = existing_sensitivity_by_lineage
            .get(&lineage)
            .map(|existing_tier| frame.sensitivity.raw_value() > existing_tier.raw_value())
            .unwrap_or(false);
        if is_update && !is_sensitivity_upgrade {
            if let Some(existing_content) = existing_content_by_lineage.get(&lineage) {
                if existing_content.as_str() == content.as_str() {
                    return Ok(ImportOutcome::SkippedUnchanged);
                }
            }
        }

        // Sensitivity floor: a re-import never lowers an existing drawer's
        // tier (supersession-downgrade defense — a hostile vault file carrying
        // a victim's exposed `moot_id` plus `sensitivity: normal` must not be
        // able to declassify the drawer). Raw values are tier-ordered
        // (normal 0 < elevated 16 < restricted 32 < secret 48), so a numeric
        // max is the floor.
        if let Some(existing_tier) = existing_sensitivity_by_lineage.get(&lineage) {
            if existing_tier.raw_value() > frame.sensitivity.raw_value() {
                frame.sensitivity = *existing_tier;
            }
        }

        // Route through capture_with_mode(Regular) so the drawer is enqueued for
        // BM25/vector encoding. WriteMode::Regular is correct for batch import:
        // the write returns immediately, the encode drain ingests asynchronously.
        // The caller (VaultBridge.import_notes) drives `await_encode_drain` when a
        // synchronous-encode guarantee is needed.
        //
        // Classify GLK's typed discipline refusal, not its Debug/display text.
        // A predecessor that cannot transition to Superseded refuses an update;
        // Contested → Superseded is admitted and is not a refusal. S-38 retries
        // a refused batch here per item so each refusal is counted and the import
        // can continue to its receipt. Other errors (storage failures, I/O) propagate.
        // `now` is epoch-MILLISECONDS at the bridge boundary and the drawer's
        // `filed_at`/`event_time` columns are epoch-milliseconds too,
        // so it flows through directly — no unit conversion, sub-second preserved.
        let drawer = match coordinator.capture_with_mode(handle, frame, now, WriteMode::Regular) {
            Ok(d) => d,
            Err(e) => {
                if let Some(reason) = discipline_violation_reason(&e) {
                    // The typed case's reason is diagnostic only. An existing
                    // lineage's refused update rolls back and has its own report
                    // counter; a new-lineage refusal is a plain skip.
                    if is_update {
                        return Ok(ImportOutcome::SkippedWithPartialWrite {
                            reason: reason.to_owned(),
                        });
                    }
                    return Ok(ImportOutcome::Skipped {
                        reason: reason.to_owned(),
                    });
                }
                return Err(verb_dispatch_failure(e));
            }
        };

        // Apply KG facts from the note: facts must land as substrate KG facts,
        // not report-only. Each FactIR triple becomes one KGFact anchored to the
        // captured drawer.
        for fact in &note.facts {
            coordinator
                .add_kg_fact(
                    handle,
                    &fact.subject,
                    &fact.predicate,
                    &fact.object,
                    &drawer.id,
                    now,
                )
                .map_err(verb_dispatch_failure)?;
        }

        // Apply scope entries as KG facts: scope must land in the substrate, not
        // as report-only drops. Each (key, value) pair becomes a KGFact:
        // subject = "scope:<key>", predicate = "has_value", object = value,
        // anchored to the captured drawer.
        for (key, value) in &note.scope {
            coordinator
                .add_kg_fact(
                    handle,
                    &format!("scope:{key}"),
                    "has_value",
                    value,
                    &drawer.id,
                    now,
                )
                .map_err(verb_dispatch_failure)?;
        }

        // Apply tags as KG facts: user-authored tags must land in a
        // queryable, exportable durable form so they round-trip import→export.
        // Each tag t becomes a KGFact: subject = "tag:<t>", predicate = "tagged",
        // object = drawer.id (the stable drawer identifier), anchored to the drawer.
        // The export path reconstructs NoteIR.tags by querying for KG facts whose
        // subject has the "tag:" prefix.
        for tag in &note.tags {
            coordinator
                .add_kg_fact(
                    handle,
                    &format!("tag:{tag}"),
                    "tagged",
                    &drawer.id,
                    &drawer.id,
                    now,
                )
                .map_err(verb_dispatch_failure)?;
        }

        // Apply kind discriminator as a KG fact when the note is not the default
        // "note" kind must land in a typed
        // durable record, not as a report-only drop). The kind field carries the
        // exchange format's open discriminator vocabulary ("fact", "journal", …).
        // subject = "record:kind", predicate = "is", object = the kind string.
        // The export path reads this fact back to reconstruct NoteIR.kind.
        if note.kind != "note" {
            coordinator
                .add_kg_fact(
                    handle,
                    "record:kind",
                    "is",
                    &note.kind,
                    &drawer.id,
                    now,
                )
                .map_err(verb_dispatch_failure)?;
        }

        let estate = coordinator
            .estate_for(handle)
            .map_err(|e| VaultKitError::VerbError(format!("{e}")))?;
        let mut tunnels_created = 0;

        // Resolve wing/room for tunnel endpoints from the node tree (the Drawer
        // struct holds no wing/room). Fall back to note frontmatter
        // when node resolution fails (e.g. no NodeStore available).
        let (drawer_wing, drawer_room) = if let Some(ns) = estate.node_store() {
            let node_names = build_node_name_map(ns, std::slice::from_ref(&drawer));
            if let Some((w, r)) = node_names.get(&drawer.parent_node_id) {
                (w.clone(), r.clone())
            } else {
                (
                    non_empty(note.frontmatter.get("wing")).unwrap_or_default(),
                    non_empty(note.frontmatter.get("room")).unwrap_or_else(|| "imported".to_owned()),
                )
            }
        } else {
            (
                non_empty(note.frontmatter.get("wing")).unwrap_or_default(),
                non_empty(note.frontmatter.get("room")).unwrap_or_else(|| "imported".to_owned()),
            )
        };

        // A `distilled_from_sources` key in an old export is ignored.

        // Create tunnels for each wikilink, skipping any whose stable
        // endpoint+label signature already exists.
        for link in &note.links {
            let target_room = if link.target.is_empty() {
                "unresolved".to_owned()
            } else {
                link.target.clone()
            };
            let sig = Self::tunnel_signature(
                &drawer_wing,
                &drawer_room,
                &target_room,
                &link.raw,
                TunnelKind::References,
            )
            .into_bytes();
            if existing_tunnel_signatures.contains(&sig) {
                continue;
            }
            let added_by_val = imported_actor(note.frontmatter.get("addedBy"), &self.added_by);
            let mut tunnel_frame = TunnelCaptureFrame::new(
                drawer_wing.clone(),
                drawer_room.clone(),
                drawer_wing.clone(), // target wing = same estate wing
                target_room,
                link.raw.clone(),
                added_by_val,
            );
            tunnel_frame.source_drawer_id = Some(drawer.id.clone());
            tunnel_frame.kind = TunnelKind::References;
            tunnel_frame.origin_class = TunnelOriginClass::Imported;

            estate
                .capture_tunnel(tunnel_frame, now)
                .map_err(|e| locus_kit_failure("capture", e))?;
            existing_tunnel_signatures.insert(sig);
            tunnels_created += 1;
        }

        if is_update {
            Ok(ImportOutcome::Updated { tunnels_created, fdc_classified: classified })
        } else {
            Ok(ImportOutcome::Written { tunnels_created, fdc_classified: classified })
        }
    }
}
