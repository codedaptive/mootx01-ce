use super::*;

impl BitmapEvaluator {
    pub(super) fn evaluate_with_chain(
        chain: &[Filter],
        frame: &RecallFrame,
        drawers: &[Drawer],
        store: &dyn DrawerStore,
        node_names: &BTreeMap<String, (String, String)>,
        ordered: bool,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        // NOT and OR must not turn an unevaluated tier into a Boolean constant.
        // Mixed roots keep their tiers: NOT and OR are decided per row, once row
        // values exist. Ordinary conjunctions and pure bitmap compositions keep the
        // existing tiers.
        let (complete_roots, tiered_roots): (Vec<_>, Vec<_>) = chain.iter().cloned()
            .partition(Self::requires_complete_evaluation);

        // 1. Per-row bitmap evaluation, with historical reconstruction
        //    when `as_of` is set. Reconstruction touches the
        //    substrate; keeping it inside the loop means rows that
        //    fail an earlier bitmap predicate after reconstruction
        //    still pay only their own audit-row scan, not the entire
        //    corpus's.
        let mut candidates: Vec<Drawer> = Vec::with_capacity(drawers.len());
        for drawer in drawers {
            let projected_for_as_of = if let Some(as_of) = frame.as_of {
                // Fold the row's audit log up to `as_of` (HLC) — one
                // projection returns all three column snapshots.
                // (single-maker HLC and event integrity: state evolves in HLC order;
                // wall-clock is not a fold axis.)
                Self::reconstruct_at(&drawer.id, as_of, store)?
            } else {
                None
            };
            let (adj, op, prov) = if frame.as_of.is_some() {
                match projected_for_as_of {
                    Some(p) => (
                        p.adjective_bitmap,
                        p.operational_bitmap,
                        p.provenance_bitmap,
                    ),
                    // No events at or before as_of — the row had no state
                    // yet; skip it from the historical view.
                    None => continue,
                }
            } else {
                (
                    drawer.adjective_bitmap,
                    drawer.operational_bitmap,
                    drawer.provenance,
                )
            };
            if !Self::evaluate_bitmap_tier(&tiered_roots, adj, op, prov) { continue; }
            let mut admitted = true;
            for filter in &complete_roots {
                if !Self::evaluate_complete(filter, drawer, adj, op, prov, node_names)? {
                    admitted = false;
                    break;
                }
            }
            if admitted { candidates.push(drawer.clone()); }
        }

        // 2. Structured-tier filters (room / wing / time / lattice).
        // wing/room resolved from node_names map keyed by parent_node_id.
        candidates.retain(|d| Self::evaluate_structured_tier(&tiered_roots, d, node_names));

        // 3. Content-tier filters (substring match).
        let mut result = Vec::with_capacity(candidates.len());
        for d in candidates {
            if Self::evaluate_content_tier(&tiered_roots, &d)? {
                result.push(d);
            }
        }

        // 4. Ordering is unnecessary for admission and sensitivity counts.
        if !ordered {
            return Ok(result);
        }
        Self::sort(result, frame.ordering, node_names, store)
    }

    /// A non-bitmap NOT/OR preserves its complete enclosing Boolean tree.
    fn requires_complete_evaluation(filter: &Filter) -> bool {
        match filter {
            Filter::All(children) => children.iter().any(Self::requires_complete_evaluation),
            Filter::Any(_) | Filter::Not(_) =>
                Self::is_structural_filter(filter) || Self::is_content_filter(filter),
            _ => false,
        }
    }

    /// Compose existing leaf predicates with their actual Boolean semantics.
    /// Bitmap leaves use the same reconstructed historical state as the fast tier.
    fn evaluate_complete(
        filter: &Filter, drawer: &Drawer, adj: i64, op: i64, prov: i64,
        node_names: &BTreeMap<String, (String, String)>,
    ) -> Result<bool, LocusKitError> {
        match filter {
            Filter::All(children) => {
                for child in children {
                    if !Self::evaluate_complete(child, drawer, adj, op, prov, node_names)? { return Ok(false); }
                }
                Ok(true)
            }
            Filter::Any(children) => {
                for child in children {
                    if Self::evaluate_complete(child, drawer, adj, op, prov, node_names)? { return Ok(true); }
                }
                Ok(false)
            }
            Filter::Not(child) => Ok(!Self::evaluate_complete(child, drawer, adj, op, prov, node_names)?),
            Filter::ContentMatches(_) => Self::evaluate_content(filter, drawer),
            _ if Self::is_structural_filter(filter) => Ok(Self::evaluate_structured(filter, drawer, node_names)),
            _ => Ok(Self::evaluate_one(filter, adj, op, prov)),
        }
    }
}
