use std::collections::HashSet;

use genius_locus_kit::handle::EstateHandle;

use super::kg_anchors::KgAnchors;
use super::kg_triple_row::KgTripleRow;
use super::kg_triple_signature::kg_triple_signature;
use super::matches_legacy_triple_id::matches_legacy_triple_id;
use super::PalaceBridge;
use crate::drawer_mapping::DrawerMapping;
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;
use crate::vault_bridge::ImportReport;

impl PalaceBridge {

    pub(super) fn import_kg_triple(
        &self,
        coordinator: &EstateCoordinator,
        row: KgTripleRow<'_>,
        handle: &EstateHandle,
        anchors: &KgAnchors<'_>,
        // Running set of `kg_triple_signature` values over subject, predicate,
        // object and the palace anchor. Starts as the pre-import estate
        // snapshot; updated in place as new facts land so within-call
        // duplicates are also caught.
        existing_kg_signatures: &mut HashSet<String>,
        now: i64,
        report: &mut ImportReport,
    ) -> Result<(), VaultKitError> {
        let KgTripleRow {
            id,
            subject,
            predicate,
            object,
            valid_from,
            valid_to,
            confidence_text,
            source_drawer_id,
        } = row;
        let KgAnchors {
            tombstoned_lineage_ids,
            post_import_lineage_ids,
            legacy_kg_signatures,
        } = anchors;
        // Reject facts whose source anchor does not exist in the estate.
        // Check tombstone first (already-withdrawn anchor), then existence check.
        if !source_drawer_id.is_empty() {
            let src_lineage = DrawerMapping::lineage_id(source_drawer_id);
            if tombstoned_lineage_ids.contains(&src_lineage) {
                report.items_skipped += 1;
                return Ok(());
            }
            // Foreign-anchor rejection: the source drawer lineage must exist in the
            // estate after all chroma+entity imports in this call. A fact whose anchor
            // was never imported (random string, alien palace, etc.) is silently
            // rejected here to prevent phantom KG facts with no substrate owner.
            if !post_import_lineage_ids.contains(&src_lineage) {
                report.items_skipped += 1;
                return Ok(());
            }
        }

        // Skip re-imported facts that are content-identical. The anchor stored
        // and inserted in the running set is the triple's source key, "" when
        // it names none, never its id, so anchorless triples with equal subject, predicate and
        // object are one claim. The stored foreign_source_key below is that
        // same value, which is what the estate snapshot reads back through
        // `dedup_anchor`; signing one value and storing another would make a
        // re-import miss the dedup.
        let sig = kg_triple_signature(subject, predicate, object, source_drawer_id);
        if existing_kg_signatures.contains(&sig) {
            report.items_skipped += 1;
            return Ok(());
        }
        // A no-key triple is also looked up by its id in the legacy snapshot:
        // an older Rust import filed the triple id in source_drawer_id.
        // Known edge: a pre-KH keyed row (no foreign key, the palace key in
        // source_drawer_id) is in that snapshot too, so it matches a no-key
        // triple whose id equals that key, with equal subject, predicate and object.
        if matches_legacy_triple_id(legacy_kg_signatures, subject, predicate, object, id, source_drawer_id) {
            report.items_skipped += 1;
            return Ok(());
        }

        // source_drawer_id is left empty: the palace key names a drawer in the
        // *foreign* estate and resolves to nothing local. The key and the
        // triple's own id ride in their own fields.
        let origin = locus_kit::kg_fact::KGFactOrigin {
            added_by: String::new(),
            foreign_source_key: source_drawer_id.to_string(),
            foreign_record_id: id.to_string(),
        };
        coordinator
            .add_kg_fact_with_origin(handle, subject, predicate, object, "", &origin, now)
            .map_err(verb_dispatch_failure)?;
        existing_kg_signatures.insert(sig);
        report.fdc_unclassified += 1;

        if let Some(vf) = valid_from.filter(|s| !s.is_empty()) {
            coordinator
                .add_kg_fact_with_origin(handle, id, "temporal:valid_from", vf, "", &origin, now)
                .map_err(verb_dispatch_failure)?;
        }
        if let Some(vt) = valid_to.filter(|s| !s.is_empty()) {
            coordinator
                .add_kg_fact_with_origin(handle, id, "temporal:valid_to", vt, "", &origin, now)
                .map_err(verb_dispatch_failure)?;
        }
        if let Some(conf) = confidence_text.and_then(|s| s.parse::<f64>().ok()) {
            coordinator
                .add_kg_fact_with_origin(
                    handle,
                    id,
                    "temporal:confidence",
                    &conf.to_string(),
                    "",
                    &origin,
                    now,
                )
                .map_err(verb_dispatch_failure)?;
        }
        Ok(())
    }
}
