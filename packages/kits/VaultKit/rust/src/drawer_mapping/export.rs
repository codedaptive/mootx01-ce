// Past the 150-line limit: `export` is one method kept whole, since splitting
// it would need a new helper signature (a logic edit). Its private helper
// `fact_passes_tier_rules` sits beside it as `export` is its only caller.

use super::{drawer_id_by_lineage, resolve_drawer_node_names, DrawerMapping, ExportProjection};
use crate::error::{verb_dispatch_failure, VaultKitError};
use crate::note_ir::NoteIR;
use crate::vault_export_scope::VaultExportScope;
use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    adjectives::{AdjectiveExportability, AdjectiveSensitivity},
    drawer::Drawer,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    kg_fact::KGFact,
    tunnel::Tunnel,
    tunnel_operational::TunnelKind,
};

impl DrawerMapping {
    // MARK: - Export: estate → IR

    /// Read an estate's drawers and outgoing `.references` tunnels and project
    /// each drawer to a `NoteIR`, enforcing the privacy-tier rules and counting
    /// what they excluded.
    ///
    /// Drawers are recalled using the `scope` parameter's filter chain plus an
    /// explicit `Filter::SensitivityAtMost(Secret)`. The explicit filter
    /// suppresses the recall evaluator's implicit `SensitivityAtMost(Elevated)`
    /// default and raises the ceiling to secret so all tiers are visible here.
    /// This makes secret/private exclusions countable: the tier rules are then
    /// enforced by partition — secret is always excluded, restricted is excluded
    /// unless `scope.includes_private_tier()`, and each drawer exclusion is
    /// counted. KG facts on exported drawers pass the same tier rules on their
    /// own bitmap (plus `Public` exportability under `Exportable`); facts
    /// dropped by them are not counted.
    ///
    /// `now` is the snapshot instant in milliseconds-since-epoch, passed by the
    /// caller so this function is deterministic (no internal wall-clock access).
    pub fn export(
        &self,
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        now: i64,
        scope: VaultExportScope,
    ) -> Result<ExportProjection, VaultKitError> {
        let mut filter_chain = scope.filter_chain();
        filter_chain.push(Filter::SensitivityAtMost(AdjectiveSensitivity::Secret));
        // Explicit full-scan limit: the recall scan is a full projection of all
        // believed drawers, not capped at the recall candidate floor (256).
        // Export is a pure filter scan (no query, no scoring); returning the
        // complete set in stable order is correct. 10_000_000 (not usize::MAX)
        // is unreachable by any realistic estate. trace_limit None: export does
        // not participate in the reward cycle.
        let recall_frame = RecallFrame {
            filter_chain,
            hydration_level: HydrationLevel::Full,
            limit: Some(10_000_000),
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        };
        let recalled = coordinator
            .recall(handle, recall_frame, now)
            .map_err(verb_dispatch_failure)?;

        // If the filtered recall returned nothing, verify
        // whether the estate is genuinely empty (or all drawers legitimately
        // filtered out by scope) versus the corpus being bricked (all rows
        // skipped due to corrupt timestamps by the scan-resilience path).
        //
        // Strategy: two-step check.
        //   Step 1 — raw COUNT(*) on the drawers table. If 0, the estate is
        //            genuinely empty — zero recall is correct, no bricking.
        //   Step 2 — if rows exist in storage, probe with an unfiltered recall
        //            (no scope, no sensitivity filter, limit 1). If THAT also
        //            returns 0 and raw COUNT > 0, then ALL rows are corrupt and
        //            the export must fail loud. If the unfiltered probe returns
        //            >= 1, the scope/sensitivity filter legitimately excluded
        //            everything (e.g. all drawers are secret or unconfirmed).
        if recalled.is_empty() {
            let raw_count = coordinator
                .count_drawer_rows(handle)
                .map_err(verb_dispatch_failure)?;
            if raw_count > 0 {
                // Storage has rows. Probe with a minimal unfiltered recall
                // (no filters, limit 1, structured hydration — no blobs) to
                // distinguish "scope filtered everything out" from "all rows
                // are corrupt".
                let probe_frame = RecallFrame {
                    filter_chain: vec![],
                    hydration_level: HydrationLevel::Structured,
                    limit: Some(1),
                    ordering: Ordering::ByEventTimeDesc,
                    as_of: None,
                    trace_limit: None,
                };
                let probe = coordinator
                    .recall(handle, probe_frame, now)
                    .map_err(verb_dispatch_failure)?;
                if probe.is_empty() {
                    // Storage has rows but even an unfiltered scan returns
                    // nothing — all rows are corrupt. Fail loud.
                    return Err(VaultKitError::ExportBrickedEstate {
                        drawer_count: raw_count,
                        reason: format!(
                            "recall returned 0 drawers even without scope filters, but storage contains {} drawer rows — likely corrupt timestamps in the drawers table. Run a repair before exporting.",
                            raw_count
                        ),
                    });
                }
                // probe returned >= 1 row — scope or sensitivity filters
                // legitimately excluded all drawers. Not bricking.
            }
        }

        // Tier partition. The predicates encode the
        // normative 4→3 mapping (Normal → normal+elevated, Private →
        // restricted, Secret → secret) — see `AdjectiveSensitivity` in
        // LocusKit's `adjectives.rs`.
        let mut drawers: Vec<Drawer> = Vec::with_capacity(recalled.len());
        let mut excluded_secret = 0usize;
        let mut excluded_private = 0usize;
        for drawer in recalled {
            // Hint drawers (AI_Charter_Hint room) are normal drawers — no export
            // exclusion. They carry user-visible memory content and are embedded
            // and recalled like any other drawer.
            let tier = drawer.adjective_sensitivity();
            if tier.is_excluded_from_bulk() {
                // Secret never rides bulk channels, under any scope.
                excluded_secret += 1;
            } else if tier.requires_owner_key_for_bulk() && !scope.includes_private_tier() {
                // Private tier rides bulk only under the explicit opt-in scope.
                excluded_private += 1;
            } else {
                drawers.push(drawer);
            }
        }

        // Resolve display names (wing, room) for all filtered drawers in one
        // batch. The Drawer struct carries no wing/room; consumers obtain them from
        // the node tree via Estate.node_store().
        let node_names = resolve_drawer_node_names(coordinator, handle, &drawers);

        // Fetch tunnels once per distinct source wing, not once per drawer.
        // Wing names are resolved from the node tree.
        let wings: std::collections::HashSet<String> = drawers
            .iter()
            .filter_map(|d| node_names.get(&d.parent_node_id).map(|(w, _)| w.clone()))
            .collect();
        let mut tunnels_by_wing: std::collections::HashMap<String, Vec<Tunnel>> =
            std::collections::HashMap::new();
        for wing in &wings {
            // The tunnel read mirrors the drawer-side tier
            // rule — the private-scope opt-in also carries
            // tunnels to restricted drawers so the exported vault keeps its
            // links. Secret-tier edges never export regardless of scope
            // (enforced inside the LocusKit gate, exactly like drawers).
            let tunnels = coordinator
                .recall_tunnels_with_ceiling(handle, wing, scope.includes_private_tier())
                .map_err(verb_dispatch_failure)?;
            tunnels_by_wing.insert(wing.clone(), tunnels);
        }

        // Query all KG facts once for the estate, then group by source_drawer_id
        // so each drawer's tags and kind can be reconstructed without an N-per-drawer
        // round-trip. Drawers with no KG facts get an empty slice.
        //
        // A fact is dropped when its drawer was excluded (secret tier,
        // out-of-scope, etc.): it could leak the existence of excluded content
        // through the KG tag/kind surface. A fact is also dropped when the fact
        // itself fails the tier rules its drawer passed (`fact_passes_tier_rules`).
        // The fact's tier comes from its own bitmap, because a fact can be filed
        // stricter than its drawer (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor).
        // Facts dropped either way are not counted in `ExportProjection`.
        // Build the included-drawer ID set before the fact loop so the guard is O(1).
        let included_drawer_ids: std::collections::HashSet<&str> =
            drawers.iter().map(|d| d.id.as_str()).collect();
        let all_kg_facts = coordinator
            .recall_kg_facts(handle)
            .map_err(verb_dispatch_failure)?;
        let mut kg_facts_by_drawer_id: std::collections::HashMap<String, Vec<&KGFact>> =
            std::collections::HashMap::new();
        for fact in &all_kg_facts {
            // Skip facts with no anchor (can't be attributed to any drawer),
            // facts anchored to a drawer the export excluded, and facts whose
            // own tier fails the rules their drawer passed.
            if fact.source_drawer_id.is_empty()
                || !included_drawer_ids.contains(fact.source_drawer_id.as_str())
                || !Self::fact_passes_tier_rules(fact, scope)
            {
                continue;
            }
            kg_facts_by_drawer_id
                .entry(fact.source_drawer_id.clone())
                .or_default()
                .push(fact);
        }

        let notes: Vec<NoteIR> = drawers
            .iter()
            .map(|drawer| {
                let (wing, room) = node_names
                    .get(&drawer.parent_node_id)
                    .cloned()
                    .unwrap_or_default();
                let refs: Vec<&Tunnel> = tunnels_by_wing
                    .get(&wing)
                    .map(|ts| {
                        ts.iter()
                            .filter(|t| {
                                t.source_drawer_id.as_deref() == Some(&drawer.id)
                                    && t.kind == TunnelKind::References
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let drawer_facts: Vec<KGFact> = kg_facts_by_drawer_id
                    .get(&drawer.id)
                    .map(|fs| fs.iter().map(|f| (*f).clone()).collect())
                    .unwrap_or_default();
                Self::note_ir_from(drawer, &wing, &room, &refs, &drawer_facts)
            })
            .collect();

        Ok(ExportProjection {
            notes,
            excluded_secret_tier: excluded_secret,
            excluded_private_tier: excluded_private,
            drawer_id_by_lineage: drawer_id_by_lineage(&drawers),
        })
    }

    /// Whether a KG fact passes the export's tier rules on its own bitmap,
    /// checked in this order: secret never rides; restricted rides only under
    /// the private-tier opt-in; under `Exportable`, only a `Public` fact rides.
    /// The predicates are the drawer partition's in `export`.
    fn fact_passes_tier_rules(fact: &KGFact, scope: VaultExportScope) -> bool {
        let fact_tier = fact.adjective_sensitivity();
        if fact_tier.is_excluded_from_bulk() {
            return false;
        }
        if fact_tier.requires_owner_key_for_bulk() && !scope.includes_private_tier() {
            return false;
        }
        scope != VaultExportScope::Exportable
            || fact.exportability() == AdjectiveExportability::Public
    }
}
