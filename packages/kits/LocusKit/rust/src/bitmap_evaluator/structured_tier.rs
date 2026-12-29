use super::*;

impl BitmapEvaluator {
    // -----------------------------------------------------------------
    // Structured-tier evaluation (§ 7.9.4 step 3)
    // -----------------------------------------------------------------

    pub(super) fn evaluate_structured_tier(
        chain: &[Filter],
        drawer: &Drawer,
        node_names: &BTreeMap<String, (String, String)>,
    ) -> bool {
        chain.iter().all(|f| Self::evaluate_structured(f, drawer, node_names))
    }

    /// Classifier — does `f` (or any of its children) name a
    /// structured-tier concern? Used by the composition cases below so
    /// a `Not(<bitmap filter>)` does not flip to `false` here at the
    /// structured tier. Composition cases that contain no structured
    /// child pass at this tier — the bitmap tier and content tier
    /// handle the children they care about.
    pub(super) fn is_structural_filter(f: &Filter) -> bool {
        match f {
            Filter::InRoom(_)
            | Filter::InWing(_)
            | Filter::LineageID(_)
            | Filter::CreatedAfter(_)
            | Filter::CreatedBefore(_)
            | Filter::EventAfter(_)
            | Filter::EventBefore(_)
            | Filter::LatticeAnchor(_)
            | Filter::LatticeUnder(_)
            | Filter::WikidataConcept(_)
            | Filter::IdIn(_) => true,
            Filter::All(fs) | Filter::Any(fs) => fs.iter().any(Self::is_structural_filter),
            Filter::Not(inner) => Self::is_structural_filter(inner),
            _ => false,
        }
    }

    pub(super) fn evaluate_structured(
        filter: &Filter,
        drawer: &Drawer,
        node_names: &BTreeMap<String, (String, String)>,
    ) -> bool {
        // wing/room display names resolved from the node tree via
        // the caller-supplied node_names map, keyed by drawer.parent_node_id.
        let names = node_names.get(&drawer.parent_node_id);
        let empty = (String::new(), String::new());
        let (wing, room) = names.unwrap_or(&empty);
        match filter {
            Filter::InRoom(r) => *room == *r,
            Filter::InWing(w) => *wing == *w,
            Filter::LineageID(l) => drawer.lineage_id == *l,
            Filter::CreatedAfter(d) => drawer.filed_at > *d,
            Filter::CreatedBefore(d) => drawer.filed_at < *d,
            // Event-time bounds are INCLUSIVE (window semantics), unlike the
            // strict CreatedAfter/Before pair: a drawer whose event_time
            // equals a window edge is inside the window.
            Filter::EventAfter(d) => drawer.event_time >= *d,
            Filter::EventBefore(d) => drawer.event_time <= *d,
            Filter::LatticeAnchor(a) => drawer.udc_code == a.udc_code,
            Filter::LatticeUnder(p) => drawer.udc_code.starts_with(p),
            // Identity scope: either UUID spelling matches (compared lowercased
            // on both sides; see `Filter::IdIn`).
            Filter::IdIn(ids) => {
                let mine = drawer.id.to_lowercase();
                ids.iter().any(|id| id.to_lowercase() == mine)
            }
            Filter::WikidataConcept(q) => {
                // Match the primary Q-ID or any secondary in the
                // comma-separated `wikidata_qids_secondary` field. The
                // secondary field is a flat comma-joined string with
                // no internal whitespace, so wrapping it with leading
                // and trailing commas lets a substring match against
                // `,Q-padded,` avoid a `Q1` false-match inside `Q11`.
                if drawer.wikidata_qid.as_deref() == Some(q.as_str()) {
                    return true;
                }
                match &drawer.wikidata_qids_secondary {
                    Some(secondary) => {
                        let padded = format!(",{},", secondary);
                        let needle = format!(",{},", q);
                        padded.contains(&needle)
                    }
                    None => false,
                }
            }
            // Composition cases evaluate ONLY their structurally-
            // relevant children. A child like `Trustworthy` is a
            // bitmap-tier concern; at the structured tier it is a
            // no-op rather than a pass that `Not` would flip to a
            // false exclusion.
            Filter::All(fs) => fs
                .iter()
                .filter(|f| Self::is_structural_filter(f))
                .all(|f| Self::evaluate_structured(f, drawer, node_names)),
            Filter::Any(fs) => {
                let structural: Vec<&Filter> = fs
                    .iter()
                    .filter(|f| Self::is_structural_filter(f))
                    .collect();
                if structural.is_empty() {
                    return true;
                }
                structural
                    .iter()
                    .any(|f| Self::evaluate_structured(f, drawer, node_names))
            }
            // Not(f): if f is not a structural filter it passes at this tier
            // (bitmap/content filters evaluate to true here); if f IS structural,
            // the Not inverts the structural evaluation.
            Filter::Not(f) => {
                !Self::is_structural_filter(f) || !Self::evaluate_structured(f, drawer, node_names)
            }
            // Bitmap and content cases pass at this tier.
            _ => true,
        }
    }
}
