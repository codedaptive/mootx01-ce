use super::{ms_to_iso8601, DrawerMapping};
use crate::note_ir::{NoteIR, OccurredAt, WikiLink};
use locus_kit::{adjectives::AdjectiveSensitivity, drawer::Drawer, kg_fact::KGFact, tunnel::Tunnel};

impl DrawerMapping {
    /// Pure projection of one drawer + its outgoing `.references` tunnels +
    /// its anchored KG facts to a `NoteIR`.
    ///
    /// `kg_facts` is the subset of KG facts whose `source_drawer_id` matches
    /// `drawer.id` and that also passed the export's tier rules. The export
    /// path pre-fetches all facts once and groups by
    /// drawer id; this function reconstructs `NoteIR.tags` and `NoteIR.kind`
    /// from the facts:
    ///
    ///   - Facts with `subject.starts_with("tag:")` and `predicate == "tagged"`
    ///     become the drawer's tag list.
    ///   - A fact with `subject == "record:kind"` and `predicate == "is"`
    ///     becomes the drawer's kind discriminator.
    ///
    /// wing organization vault layout:
    ///   - stable_source_key: `"<wing>/<room>/<slug>"` — wing is the top-level
    ///     vault folder (wing organization Consequences: wing = top folder; all drawers
    ///     including hint memories in AI_Charter_Hint room export normally).
    ///     Layout is wing-aware and wing-scopable.
    ///   - frontmatter gains `moot_id`: the drawer's `lineage_id` UUID string
    ///     (the STABLE UUID, not `drawer.id` which the supersession cascade re-mints).
    ///   - original_path: the substrate room (not the vault path).
    ///   - NoteIR.moot_id: set to `drawer.lineage_id` for identity pass-through.
    ///
    /// Wing round-trip note: wing is preserved in the vault folder path
    /// AND in the `wing` frontmatter key. On re-import, `make_capture_frame` reads
    /// the wing from `frontmatter["wing"]` and (a) strips it from path_components
    /// used for the room value and (b) sets `CaptureFrame.wing` so the capture verb
    /// routes the drawer into the correct named wing. The round-trip is fully
    /// faithful: a drawer exported from "User Canon" re-imports into "User Canon",
    /// not into `DEFAULT_WING_NAME`.
    pub fn note_ir_from(drawer: &Drawer, wing: &str, room: &str, references: &[&Tunnel], kg_facts: &[KGFact]) -> NoteIR {
        // Human-readable slug from the drawer's content. Collision-safe via UUID suffix.
        let slug = Self::slug(&drawer.content, &drawer.id);
        // Path: <wing>/<room>/<slug> — wing is the top-level vault folder.
        // Wing and room are resolved from the node tree and passed by the caller.
        let stable_key = format!("{}/{}/{}", wing, room, slug);

        let mut frontmatter: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();
        frontmatter.insert("wing".to_owned(), wing.to_owned());
        frontmatter.insert("room".to_owned(), room.to_owned());
        frontmatter.insert("udc".to_owned(), drawer.udc_code.clone());
        frontmatter.insert("addedBy".to_owned(), drawer.added_by.clone());
        frontmatter.insert("embeddingModelID".to_owned(), drawer.embedding_model_id.clone());
        // Capture channel and content kind ride frontmatter as their integer raw
        // values so a round-trip preserves
        // the operational-bitmap axes.
        frontmatter.insert("captureChannel".to_owned(), drawer.capture_channel().raw_value().to_string());
        frontmatter.insert("contentKind".to_owned(), drawer.content_kind().raw_value().to_string());
        // moot_id: the STABLE lineage UUID. On re-import this wins over the FNV
        // hash of the stable_source_key as the lineage_id for the capture frame.
        // Using lineage_id (not drawer.id) ensures renames and re-exports don't
        // mint a new lineage — the drawer is always found by its stable UUID.
        frontmatter.insert("moot_id".to_owned(), drawer.lineage_id.to_string());
        // Origin date rides frontmatter (no substrate origin-date column).
        // `created:` is the Obsidian key the adapter reads back.
        // drawer.event_time is epoch MILLISECONDS — format it with
        // ms_to_iso8601 so the exported `created:` date keeps sub-second
        // precision.
        let event_iso = ms_to_iso8601(drawer.event_time);
        frontmatter.insert("created".to_owned(), event_iso.clone());

        if let Some(qid) = &drawer.wikidata_qid {
            if !qid.is_empty() {
                frontmatter.insert("wikidataQID".to_owned(), qid.clone());
            }
        }
        // Sensitivity rides frontmatter so a round-trip preserves the tier
        // (import reads the key back into `CaptureFrame.sensitivity`). `Normal`
        // is omitted — it is the
        // capture default, so absence round-trips to the same value and
        // pre-existing exports stay byte-identical.
        let tier = drawer.adjective_sensitivity();
        if tier != AdjectiveSensitivity::Normal {
            frontmatter.insert("sensitivity".to_owned(), Self::sensitivity_label(tier).to_owned());
        }

        // Export builds a `WikiLink` from each `.references` tunnel's label, verbatim.
        // A `_distilled_from`-labelled tunnel is dropped, so it is never exported as a link.
        // No `distilled_from_sources` key is emitted.
        let links: Vec<WikiLink> = references
            .iter()
            .filter(|t| t.label != "_distilled_from")
            .map(|t| WikiLink::new(t.label.clone(), None, t.label.clone()))
            .collect();

        // Reconstruct tags from KG facts.
        // Facts with subject "tag:<t>" and predicate "tagged" were filed on
        // import; the tag value is the suffix after the "tag:" prefix.
        // Sorted for stable, deterministic output.
        let mut tags: Vec<String> = kg_facts
            .iter()
            .filter(|f| f.subject.starts_with("tag:") && f.predicate == "tagged")
            .map(|f| f.subject["tag:".len()..].to_owned())
            .collect();
        tags.sort();

        // Reconstruct kind from KG facts.
        // A fact with subject "record:kind" and predicate "is" was filed on
        // import when kind != "note"; absence means the default "note" kind.
        let kind = kg_facts
            .iter()
            .find(|f| f.subject == "record:kind" && f.predicate == "is")
            .map(|f| f.object.clone())
            .unwrap_or_else(|| "note".to_owned());

        let mut note = NoteIR::with_moot_id(
            stable_key,
            vec![crate::note_ir::Block::markdown(drawer.content.clone())],
            frontmatter,
            links,
            tags,
            room.to_owned(), // original_path: room only — no wing prefix (resolved from node tree)
            Some(OccurredAt::new(event_iso)),
            None,
            Some(drawer.lineage_id), // moot_id: the stable lineage UUID
        );
        note.kind = kind;
        note
    }
}
