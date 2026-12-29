use super::build_node_name_map::build_node_name_map;
use super::non_empty::non_empty;
use super::{imported_actor, DrawerMapping};
use crate::error::{verb_dispatch_failure, locus_kit_failure, VaultKitError};
use crate::note_ir::NoteIR;
use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    frames::{CaptureFrame, TunnelCaptureFrame},
    tunnel_operational::{TunnelKind, TunnelOriginClass},
};

impl DrawerMapping {
    /// Apply post-capture work (KG facts + tunnels) for a note whose drawer
    /// was already inserted by `capture_batch`. Called per-note AFTER the
    /// batch transaction commits so `drawer.id` is available.
    ///
    /// `existing_tunnel_signatures` holds each signature's UTF-8 bytes, matching Swift.
    ///
    /// Returns the number of tunnels created.
    pub fn apply_note_post_capture(
        &self,
        note: &NoteIR,
        frame: &CaptureFrame,
        drawer: &locus_kit::drawer::Drawer,
        coordinator: &mut EstateCoordinator,
        handle: &EstateHandle,
        existing_tunnel_signatures: &mut std::collections::HashSet<Vec<u8>>,
        now: i64,
    ) -> Result<usize, VaultKitError> {
        // KG facts (facts, scope, tags, kind) — same logic as import_note.
        for fact in &note.facts {
            coordinator
                .add_kg_fact(handle, &fact.subject, &fact.predicate, &fact.object, &drawer.id, now)
                .map_err(verb_dispatch_failure)?;
        }
        for (key, value) in &note.scope {
            coordinator
                .add_kg_fact(handle, &format!("scope:{key}"), "has_value", value, &drawer.id, now)
                .map_err(verb_dispatch_failure)?;
        }
        for tag in &note.tags {
            coordinator
                .add_kg_fact(handle, &format!("tag:{tag}"), "tagged", &drawer.id, &drawer.id, now)
                .map_err(verb_dispatch_failure)?;
        }
        if note.kind != "note" {
            coordinator
                .add_kg_fact(handle, "record:kind", "is", &note.kind, &drawer.id, now)
                .map_err(verb_dispatch_failure)?;
        }

        let estate = coordinator
            .estate_for(handle)
            .map_err(|e| VaultKitError::VerbError(format!("{e}")))?;
        let mut tunnels_created = 0;

        let (drawer_wing, drawer_room) = if let Some(ns) = estate.node_store() {
            let node_names = build_node_name_map(ns, std::slice::from_ref(drawer));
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

        let added_by_val = imported_actor(note.frontmatter.get("addedBy"), &frame.added_by);

        // Each link whose signature is not already present becomes a `.references` tunnel
        // labelled with its raw text. A `distilled_from_sources` key in an old export is ignored.
        for link in &note.links {
            let target_room = if link.target.is_empty() { "unresolved".to_owned() } else { link.target.clone() };
            let sig = Self::tunnel_signature(&drawer_wing, &drawer_room, &target_room, &link.raw, TunnelKind::References).into_bytes();
            if existing_tunnel_signatures.contains(&sig) { continue; }
            let mut tunnel_frame = TunnelCaptureFrame::new(
                drawer_wing.clone(), drawer_room.clone(), drawer_wing.clone(), target_room,
                link.raw.clone(), added_by_val.clone(),
            );
            tunnel_frame.source_drawer_id = Some(drawer.id.clone());
            tunnel_frame.kind = TunnelKind::References;
            tunnel_frame.origin_class = TunnelOriginClass::Imported;
            estate.capture_tunnel(tunnel_frame, now).map_err(|e| locus_kit_failure("capture", e))?;
            existing_tunnel_signatures.insert(sig);
            tunnels_created += 1;
        }
        Ok(tunnels_created)
    }
}
