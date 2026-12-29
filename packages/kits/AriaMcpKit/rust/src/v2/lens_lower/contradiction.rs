//! `CoordinatorRecallLensLower::contradiction`: the contradiction lens.

use std::collections::{BTreeMap, BTreeSet};

use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};

use serving_lib::JsonValue;
use crate::v2::recall_lens::{V2RecallLensAdmission, V2RecallLensError, V2RecallLensRequest, V2RecallLensResult};
use super::{CoordinatorRecallLensLower, result, row};

impl CoordinatorRecallLensLower {
    pub(super) fn contradiction(
        &self,
        admission: &V2RecallLensAdmission,
        request: &V2RecallLensRequest,
    ) -> Result<V2RecallLensResult, V2RecallLensError> {
        // The v2 projection consumes the persisted output of the atomic hunt
        // directly and never reparses its rendered report.
        let coordinator = self.coordinator.lock().map_err(|_| ())?;
        // Restrict the population before deriving rows or aggregates. Counts
        // are part of the product, so counting protected rows would disclose
        // their existence even when their contents remain redacted. Endpoint
        // ids within kept (Normal/Elevated) tunnel
        // rows are always emitted — an id is not body-derived content
        // (WITHHELD-ID-ONLY = a).
        let tunnels = coordinator
            .all_tunnels(&admission.estate_handle)
            .map_err(|_| ())?
            .into_iter()
            .filter(|tunnel| {
                tunnel.kind == TunnelKind::Contradicts
                    && tunnel.tombstoned_at.is_none()
                    && matches!(tunnel.lifecycle(), TunnelLifecycle::Active | TunnelLifecycle::Proposed)
                    && tunnel.adjective_sensitivity().is_bulk_exportable()
            })
            .collect::<Vec<_>>();
        let total_contradiction_count = tunnels.len() as i64;
        let emitted_tunnels = tunnels.iter().take(50).collect::<Vec<_>>();
        let contradicts_tunnels = emitted_tunnels
            .into_iter()
            .map(|tunnel| {
                let mut row = row([
                    ("id", JsonValue::String(tunnel.id.clone())),
                    (
                        "lifecycle",
                        JsonValue::String(match tunnel.lifecycle() {
                            TunnelLifecycle::Proposed => "proposed".to_owned(),
                            _ => "active".to_owned(),
                        }),
                    ),
                ]);
                if let Some(source) = tunnel.source_drawer_id.as_ref() {
                    row.insert("source_drawer_id".to_owned(), JsonValue::String(source.clone()));
                }
                if let Some(target) = tunnel.target_drawer_id.as_ref() {
                    row.insert("target_drawer_id".to_owned(), JsonValue::String(target.clone()));
                }
                row
            })
            .collect::<Vec<_>>();

        // Fact conflicts are likewise derived only from caller-admissible
        // facts, preventing chosen-input probes against protected values.
        let facts = coordinator
            .recall_kg_facts(&admission.estate_handle)
            .map_err(|_| ())?
            .into_iter()
            .filter(|fact| fact.adjective_sensitivity().is_bulk_exportable())
            .collect::<Vec<_>>();
        let mut facts_by_key = BTreeMap::<(String, String), Vec<_>>::new();
        for fact in facts {
            facts_by_key
                .entry((fact.subject.to_lowercase(), fact.predicate.to_lowercase()))
                .or_default()
                .push(fact);
        }
        let total_conflicting_fact_group_count = facts_by_key
            .iter()
            .filter(|(_, facts)| facts.iter().map(|fact| fact.object.to_lowercase()).collect::<BTreeSet<_>>().len() > 1)
            .count() as i64;
        let conflicting_facts = facts_by_key
            .into_iter()
            .filter(|(_, facts)| facts.iter().map(|fact| fact.object.to_lowercase()).collect::<BTreeSet<_>>().len() > 1)
            .take(20)
            .map(|((subject, predicate), mut facts)| {
                // Sort by filed_at then object text so that facts filed in the same
                // instant come out in a stable, deterministic order. filed_at alone
                // is insufficient because two facts can share the same instant;
                // object text is the only remaining stable key.
                // filed_at is i64 epoch milliseconds — exactly the granularity that
                // survives SQLite TEXT ISO8601 storage (three fractional digits).
                // This comparator needs no normalisation: the type already enforces
                // the persisted granularity.
                facts.sort_by(|a, b| a.filed_at.cmp(&b.filed_at).then_with(|| a.object.cmp(&b.object)));
                let mut seen = BTreeSet::new();
                let objects = facts
                    .into_iter()
                    .filter_map(|fact| seen.insert(fact.object.to_lowercase()).then_some(JsonValue::String(fact.object)))
                    .collect::<Vec<_>>();
                row([
                    ("subject", JsonValue::String(subject)),
                    ("predicate", JsonValue::String(predicate)),
                    ("objects", JsonValue::Array(objects)),
                ])
            })
            .collect::<Vec<_>>();

        Ok(result(
            request.operation,
            vec![row([
                ("contradicts_tunnels", JsonValue::Array(contradicts_tunnels.into_iter().map(JsonValue::Object).collect())),
                ("conflicting_facts", JsonValue::Array(conflicting_facts.into_iter().map(JsonValue::Object).collect())),
                ("total_contradiction_count", JsonValue::Integer(total_contradiction_count)),
                ("total_conflicting_fact_group_count", JsonValue::Integer(total_conflicting_fact_group_count)),
                // Compatibility fields cannot encode a protected population.
                ("withheld_contradiction_count", JsonValue::Integer(0)),
                ("withheld_conflicting_fact_group_count", JsonValue::Integer(0)),
            ])],
        ))
    }
}
