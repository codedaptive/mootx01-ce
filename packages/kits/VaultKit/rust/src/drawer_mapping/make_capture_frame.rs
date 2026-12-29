// Past the 150-line limit: `make_capture_frame` is one method kept whole,
// since splitting it would need a new helper signature (a logic edit).

use super::non_empty::non_empty;
use super::{imported_actor, iso8601_to_ms, DrawerMapping};
use crate::note_ir::NoteIR;
use crate::parse_hyphenated_uuid::parse_hyphenated_uuid;
use locus_kit::{
    drawer_operational::{CaptureChannel, DrawerFeatureFlags},
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
    provenance::{Channel, SourceType},
};

impl DrawerMapping {
    /// Build the `CaptureFrame` for a note. Returns the frame plus whether a
    /// real classification (explicit frontmatter `udc`) was used. FDC
    /// classification is owned by the GeniusLocusKit capture seam in both ports
    /// (R-118), not by this port, so only the frontmatter `udc` can produce
    /// `classified = true`.
    pub fn make_capture_frame(&self, note: &NoteIR, content: &str) -> (CaptureFrame, bool) {
        // Room resolution — priority order:
        //   1. Explicit frontmatter `room` (round-trip identity; always wins).
        //   2. Wing-prefix stripping: if the first path_component matches
        //      the `wing` frontmatter value and there is more than one component,
        //      strip the wing prefix before joining the remainder as the room.
        //   3. Full hierarchy from `path_components` joined with "/" when more than
        //      one component is present (e.g. ["projects","alpha","notes"] →
        //      "projects/alpha/notes"). Maps vault hierarchy to room depth without
        //      loss.
        //   4. The leaf of `original_path` (back-compat for callers that supply
        //      only original_path).
        //   5. Hard default "imported" so I-5's non-empty room guard always holds.
        //
        // Wing resolution: `CaptureFrame.wing` routes the drawer into
        // the named wing at capture time. Priority order:
        //   1. Frontmatter `wing` key — written by VaultKit on export, so a
        //      round-trip import restores the original wing faithfully.
        //   2. None → DEFAULT_WING_NAME ("Agentic Memory") at the substrate seam.
        //      Human notes with no wing context land in the default wing.
        let room_candidate = if let Some(explicit) = non_empty(note.frontmatter.get("room")) {
            explicit
        } else {
            // Determine content_components, stripping the wing prefix if the first
            // component matches the `wing` frontmatter value (wing organization vault layout).
            let wing_key = note.frontmatter.get("wing").map(|s| s.as_str()).unwrap_or("");
            let content_components: &[String] =
                if !wing_key.is_empty()
                    && note.path_components.first().map(|s| s.as_str()) == Some(wing_key)
                    && note.path_components.len() > 1
                {
                    // First component is the wing folder — strip it; the rest is the room path.
                    &note.path_components[1..]
                } else {
                    &note.path_components
                };

            if content_components.len() > 1 {
                content_components.join("/")
            } else if let Some(first) = content_components.first() {
                first.clone()
            } else {
                note.original_path
                    .split('/')
                    .rfind(|s| !s.is_empty())
                    .unwrap_or("")
                    .to_owned()
            }
        };
        let room = if room_candidate.is_empty() { "imported".to_owned() } else { room_candidate };

        let added_by_value = imported_actor(note.frontmatter.get("addedBy"), &self.added_by);
        let model_value = non_empty(note.frontmatter.get("embeddingModelID"))
            .unwrap_or_else(|| self.embedding_model_id.clone());

        // UDC resolution (one-door principle):
        //   1. Explicit frontmatter `udc` (a pre-classified note): passed through
        //      unchanged — the GLK seam preserves any non-sentinel anchor.
        //   2. Deterministic fallback "000" (the unclassified sentinel): the GLK
        //      seam (`capture_with_mode`) classifies via Fdc::encode_anchor when
        //      it sees this sentinel and the content is non-empty. Classification
        //      happens once at the seam, not per caller.
        let resolved_udc = non_empty(note.frontmatter.get("udc"));
        let classified = resolved_udc.is_some();
        let udc_code = resolved_udc.unwrap_or_else(|| self.fallback_udc.clone());

        // Feature flags: hasLinks (bit 15), hasAttachments (bit 12) and the
        // vault-class mark (bit 30) in the operational bitmap. Values match
        // `DrawerFeatureFlags` constants in LocusKit's `drawer_operational/`
        // (`HAS_ATTACHMENTS`, `HAS_LINKS`: `drawer_feature_flags_field_bits.rs`;
        // `IS_VAULT_CLASS`: `drawer_feature_flags_operational_bits.rs`).
        let mut feature_flags: i64 = 0;
        if !note.links.is_empty() {
            feature_flags |= DrawerFeatureFlags::HAS_LINKS;
        }
        if note.source.is_some() {
            feature_flags |= DrawerFeatureFlags::HAS_ATTACHMENTS;
        }
        // Vault-class (LocusKit operational bit 30, rulings J2 A and V1 A):
        // every drawer a vault import captures is marked, so the Jev judge's
        // gate keeps its text on the device. Set here, the one frame builder
        // behind every vault import path; `vault_class_marker` marks drawers
        // imported before. Bit 18 is the reserved locked zone and is not set.
        feature_flags |= DrawerFeatureFlags::IS_VAULT_CLASS;

        let mut frame = CaptureFrame::new(
            content,
            // CaptureChannel::ImportedFile (raw 3).
            CaptureChannel::ImportedFile,
            room,
            LatticeAnchor {
                udc_code,
                udc_facets: None,
                wikidata_qid: non_empty(note.frontmatter.get("wikidataQID")),
                wikidata_qids_secondary: None,
            },
            added_by_value,
            model_value,
        );
        // ContentKind::Prose (the default from CaptureFrame::new) is correct.
        // Provenance: SourceType::Imported + Channel::FileImport record the import origin.
        frame.source_type = SourceType::Imported;
        frame.provenance_channel = Channel::FileImport;
        // Sensitivity preserved from the IR when the adapter supplies it
        // (import is ungated, but the tier rides in).
        // Absent or unrecognised labels land at the `Normal` capture default
        // rather than failing the import.
        if let Some(label) = non_empty(note.frontmatter.get("sensitivity")) {
            if let Some(tier) = Self::sensitivity_from_label(&label) {
                frame.sensitivity = tier;
            }
        }
        // Identity resolution priority (Decision B1):
        //   1. note.moot_id — explicit UUID from frontmatter `moot_id` (rename-safe).
        //   2. frontmatter["moot_id"] string, parsed only in the hyphenated UUID
        //      form, as Swift's UUID(uuidString:) (S-567); any other spelling
        //      counts as no id.
        //   3. FNV-1a 128-bit hash of stable_source_key (original idempotency anchor).
        //
        // Using moot_id from the note ensures a re-import after a vault rename
        // still finds the existing drawer by lineage — the note's identity is the
        // substrate's lineage_id, not the file path.
        let lineage = note
            .moot_id
            .or_else(|| {
                note.frontmatter
                    .get("moot_id")
                    .and_then(|s| parse_hyphenated_uuid(s))
            })
            .unwrap_or_else(|| Self::lineage_id(note.stable_source_key.as_str()));
        frame.lineage_id = Some(lineage);
        frame.feature_flags = feature_flags;
        // Event time from origin date, if available. Clamp to the RFC-3339
        // round-trippable range (years 0001–9999) before passing to the capture
        // frame. The write side (iso8601() in PersistenceKit's sqlite.rs) also
        // clamps, so this is defence-in-depth: a vault with a wildly out-of-range
        // `created` frontmatter value (year < 0001 or > 9999) won't become a
        // poison timestamp in the drawers table. Values outside the range are
        // replaced with None so capture uses the caller's `now` as the event time.
        //
        // Range in seconds (matching PersistenceKit's clamp constants):
        //   MIN_ROUND_TRIP_SECS = -62_135_596_800  (year 0001-01-01T00:00:00Z)
        //   MAX_ROUND_TRIP_SECS =  253_402_300_799  (year 9999-12-31T23:59:59Z)
        // In milliseconds:
        //   MIN = -62_135_596_800_000
        //   MAX =  253_402_300_799_000
        frame.event_time = note.origin_date.as_ref().and_then(|o| {
            let ms = iso8601_to_ms(&o.iso8601)?;
            const MIN_MS: i64 = -62_135_596_800_000;
            const MAX_MS: i64 = 253_402_300_799_000;
            if !(MIN_MS..=MAX_MS).contains(&ms) {
                // Out of range: ignore the frontmatter timestamp; capture
                // uses the caller's `now` as the event time.
                None
            } else {
                Some(ms)
            }
        });

        // Wing resolution (wing organization, see comment above).
        // Frontmatter `wing` was written by VaultKit on export and is the
        // authoritative source for round-trip import. Human-authored notes
        // with no frontmatter wing get None → DEFAULT_WING_NAME at the seam.
        frame.wing = non_empty(note.frontmatter.get("wing"));

        (frame, classified)
    }
}
