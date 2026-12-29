// One trait impl of 773 lines; it stays whole under the small-files conversion's no-logic-change rule (Rust allows one impl of a trait per type).

use super::DrawerStore;
use crate::drawer_store::{AtomicConflictProposalBatchOutcome, AtomicConflictProposalRequest, CaptureRequest, ExpungeOutcome, LineageOccupancy};
use crate::diary_entry::DiaryEntry;
use crate::drawer::Drawer;
use crate::adjectives::State;
use crate::association::Association;
use crate::container_fingerprint_store::RoomLevelEntry;
use crate::error::LocusKitError;
use crate::estate_types::RowID;
use crate::kg_fact::KGFact;
use crate::fact_derivation_binding::{FactDerivationAcceptanceWriter, FactDerivationPublicationContext};
use crate::learned_reference::LearnedReference;
use crate::manifest::ManifestValues;
use crate::proposal::Proposal;
use crate::recall_trace_item::RecallTraceItem;
use crate::source_catalog_entry::SourceCatalogEntry;
use crate::summaries::{RoomSummary, WingSummary};
use crate::tunnel::Tunnel;
use persistence_kit::storage::Storage;
use std::collections::BTreeMap;
use std::sync::Arc;
use substrate_lib::row_state::RowVerb;
use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

// ── Blanket impl: Arc<dyn DrawerStore> as a DrawerStore ──────────────────────
//
// Allows callers that hold a type-erased `Arc<dyn DrawerStore>` to pass it
// directly into generic functions and types that require `S: DrawerStore`.
// The `AutonomicGovernor` in ARIA_MCP uses this: it receives the registry's
// `Arc<dyn DrawerStore>` at construction and passes it to `EstateDreamingSink`
// and `EstateMaintenanceSink`, both of which are generic over `S: DrawerStore`.
// Every method delegates to the inner trait object via `self.as_ref()`.
//
// `DrawerStore` is object-safe (no generic methods, no `Self`-sized bounds),
// so this blanket impl is sound. `Arc<dyn DrawerStore>` is `Send + Sync`
// because `DrawerStore: Send + Sync` — the underlying store is the same
// concrete object either way.
#[allow(clippy::too_many_arguments)]
impl DrawerStore for std::sync::Arc<dyn DrawerStore> {
    fn set_source_mutation_observer(&self, observer: Option<Arc<dyn crate::source_mutation::SourceMutationObserver>>) -> bool { self.as_ref().set_source_mutation_observer(observer) }
    fn has_source_mutation_observer(&self) -> bool { self.as_ref().has_source_mutation_observer() }
    fn install_fact_derivation_acceptance_source(&self, source: Option<Arc<dyn crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource>>) -> bool { self.as_ref().install_fact_derivation_acceptance_source(source) }
    fn fact_derivation_acceptance_source(&self) -> Option<Arc<dyn crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource>> { self.as_ref().fact_derivation_acceptance_source() }
    fn storage(&self) -> Option<Arc<dyn Storage>> {
        self.as_ref().storage()
    }
    fn atomic_file_conflict_proposals(
        &self,
        requests: &[AtomicConflictProposalRequest],
        now: i64,
    ) -> Result<AtomicConflictProposalBatchOutcome, LocusKitError> {
        self.as_ref().atomic_file_conflict_proposals(requests, now)
    }
    fn resolve_node_names(
        &self,
        parent_node_ids: &[String],
    ) -> Result<BTreeMap<String, (String, String)>, LocusKitError> {
        self.as_ref().resolve_node_names(parent_node_ids)
    }
    fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
        self.as_ref().read_manifest()
    }
    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        self.as_ref().set_meta(key, value)
    }
    fn get_meta(&self, key: &str) -> Result<Option<String>, LocusKitError> {
        self.as_ref().get_meta(key)
    }
    fn add_drawer(&self, drawer: &Drawer, now: i64) -> Result<(), LocusKitError> {
        self.as_ref().add_drawer(drawer, now)
    }
    fn insert_capture_batch(&self, drawers: &[Drawer], now: i64) -> Result<(), LocusKitError> {
        self.as_ref().insert_capture_batch(drawers, now)
    }
    fn add_drawer_with_metadata(&self, request: &CaptureRequest, now: i64) -> Result<Drawer, LocusKitError> {
        self.as_ref().add_drawer_with_metadata(request, now)
    }
    fn insert_capture_batch_with_metadata(&self, requests: &[CaptureRequest], now: i64) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().insert_capture_batch_with_metadata(requests, now)
    }
    fn get_drawer(&self, id: &str) -> Result<Option<Drawer>, LocusKitError> {
        self.as_ref().get_drawer(id)
    }
    fn get_drawers(&self, ids: &[&str]) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().get_drawers(ids)
    }
    fn get_drawers_at(
        &self,
        ids: &[String],
        hydration_level: crate::filter::HydrationLevel,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().get_drawers_at(ids, hydration_level)
    }
    fn occupied_lineage_ids(
        &self,
        lineage_ids: &[uuid::Uuid],
    ) -> Result<LineageOccupancy, LocusKitError> {
        self.as_ref().occupied_lineage_ids(lineage_ids)
    }
    fn drawers_carrying_lineages(
        &self,
        lineage_ids: &[uuid::Uuid],
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().drawers_carrying_lineages(lineage_ids)
    }
    fn drawers_in_wing(&self, wing: &str) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().drawers_in_wing(wing)
    }
    fn drawers_in_wing_room(&self, wing: &str, room: &str) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().drawers_in_wing_room(wing, room)
    }
    fn drawers_by_source(&self, source_file: &str) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().drawers_by_source(source_file)
    }
    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().all_drawers()
    }
    fn all_drawers_bounded(&self, limit: Option<usize>) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().all_drawers_bounded(limit)
    }
    fn all_drawers_bounded_projected(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().all_drawers_bounded_projected(limit)
    }
    fn active_drawers_after(
        &self,
        after_id: Option<&str>,
        limit: usize,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().active_drawers_after(after_id, limit)
    }
    fn active_corpus_content_ids_limited(
        &self,
        limit: usize,
    ) -> Result<Vec<RowID>, LocusKitError> {
        self.as_ref().active_corpus_content_ids_limited(limit)
    }
    fn all_drawers_bounded_desc(&self, limit: Option<usize>) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().all_drawers_bounded_desc(limit)
    }
    fn all_drawers_bounded_projected_desc(
        &self,
        limit: Option<usize>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().all_drawers_bounded_projected_desc(limit)
    }
    fn drawer_ids(&self) -> Result<Vec<RowID>, LocusKitError> {
        self.as_ref().drawer_ids()
    }
    fn mutate_provenance(
        &self,
        drawer_id: &str,
        new_provenance: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().mutate_provenance(drawer_id, new_provenance, changed_by, reason, now)
    }
    fn mutate_adjective(
        &self,
        drawer_id: &str,
        new_adjective: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().mutate_adjective(drawer_id, new_adjective, changed_by, reason, now)
    }
    fn mutate_operational(
        &self,
        drawer_id: &str,
        new_operational: i64,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().mutate_operational(drawer_id, new_operational, changed_by, reason, now)
    }
    fn mutate_state(
        &self,
        drawer_id: &str,
        new_state: State,
        via: RowVerb,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().mutate_state(drawer_id, new_state, via, changed_by, reason, now)
    }
    fn lineage_chain(&self, drawer_id: &str) -> Result<Vec<String>, LocusKitError> {
        self.as_ref().lineage_chain(drawer_id)
    }
    fn expunge_gated(
        &self,
        drawer_id: &str,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
        seal_audit: bool,
        sensitivity_ceiling: crate::adjectives::AdjectiveSensitivity,
        exportable_only: bool,
    ) -> Result<ExpungeOutcome, LocusKitError> {
        self.as_ref().expunge_gated(drawer_id, changed_by, reason, now, seal_audit, sensitivity_ceiling, exportable_only)
    }
    fn set_ssc_facts(&self, drawer_id: &str, facts: Option<&str>, now: i64) -> Result<usize, LocusKitError> {
        self.as_ref().set_ssc_facts(drawer_id, facts, now)
    }
    fn update_dataset_content(&self, drawer_id: &str, content: &str, now: i64) -> Result<usize, LocusKitError> {
        self.as_ref().update_dataset_content(drawer_id, content, now)
    }
    fn set_span_indexed_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError> {
        self.as_ref().set_span_indexed_at(drawer_id, now)
    }
    fn span_index_debt_batch(
        &self,
        limit: usize,
        after_drawer_id: Option<&str>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().span_index_debt_batch(limit, after_drawer_id)
    }
    fn count_span_index_debt(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_span_index_debt()
    }
    fn set_fact_vectors_indexed(&self, fact_id: &str, indexed: bool) -> Result<usize, LocusKitError> {
        self.as_ref().set_fact_vectors_indexed(fact_id, indexed)
    }
    fn fact_vector_debt_batch(
        &self,
        limit: usize,
        after_fact_id: Option<&str>,
    ) -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.as_ref().fact_vector_debt_batch(limit, after_fact_id)
    }
    fn count_fact_vector_debt(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_fact_vector_debt()
    }
    fn retired_fact_vector_holders(&self, limit: usize, after_fact_id: Option<&str>) -> Result<Vec<String>, LocusKitError> {
        self.as_ref().retired_fact_vector_holders(limit, after_fact_id)
    }
    fn count_retired_fact_vector_holders(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_retired_fact_vector_holders()
    }
    fn set_facts_extracted_at(&self, drawer_id: &str, now: i64) -> Result<usize, LocusKitError> {
        self.as_ref().set_facts_extracted_at(drawer_id, now)
    }
    fn set_facts_extracted_if_content_matches(
        &self, drawer_id: &str, expected_content: &str, now: i64
    ) -> Result<usize, LocusKitError> {
        self.as_ref().set_facts_extracted_if_content_matches(drawer_id, expected_content, now)
    }
    fn mark_fact_extraction_rejected(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, now: i64) -> Result<Option<usize>, LocusKitError> {
        self.as_ref().mark_fact_extraction_rejected(source_id, expected_content, recipe_id, now)
    }
    fn mark_fact_extraction_settled(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, now: i64) -> Result<Option<usize>, LocusKitError> {
        self.as_ref().mark_fact_extraction_settled(source_id, expected_content, recipe_id, now)
    }
    fn count_fact_extraction_rejected(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_fact_extraction_rejected()
    }
    fn count_tunnel_rows(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_tunnel_rows()
    }
    fn count_tunnel_states(&self) -> Result<crate::status_counts::TunnelStateCounts, LocusKitError> {
        self.as_ref().count_tunnel_states()
    }
    fn count_kg_fact_rows(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_kg_fact_rows()
    }
    fn count_node_rows(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_node_rows()
    }
    fn count_tombstoned_node_rows(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_tombstoned_node_rows()
    }
    fn set_anomalous_flag(&self, drawer_id: &str, anomalous: bool, now: i64) -> Result<usize, LocusKitError> {
        self.as_ref().set_anomalous_flag(drawer_id, anomalous, now)
    }
    fn respond_to_tunnel(
        &self,
        tunnel_id: &str,
        accept: bool,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().respond_to_tunnel(tunnel_id, accept, changed_by, reason, now)
    }
    fn publish_extracted_facts(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, facts: &[crate::kg_fact::KGFact], now: i64) -> Result<Option<usize>, LocusKitError> {
        self.as_ref().publish_extracted_facts(source_id, expected_content, recipe_id, facts, now)
    }
    fn publish_extracted_facts_with_derivation(&self, source_id: &str, expected_content: &str,
        recipe_id: &str, facts: &[KGFact], now: i64,
        context: &FactDerivationPublicationContext,
        accept_derivation: &mut FactDerivationAcceptanceWriter<'_>
    ) -> Result<Option<usize>, LocusKitError> {
        self.as_ref().publish_extracted_facts_with_derivation(source_id, expected_content, recipe_id,
            facts, now, context, accept_derivation)
    }
    fn inherit_stored_fact_identities(&self, source_id: &str, work_key_digest: &str, facts: &[KGFact])
        -> Result<Vec<KGFact>, LocusKitError> {
        self.as_ref().inherit_stored_fact_identities(source_id, work_key_digest, facts)
    }
    fn refresh_transferred_facts(&self, source_id: &str, facts: &[KGFact], now: i64,
        context: &FactDerivationPublicationContext,
        accept_derivation: &mut FactDerivationAcceptanceWriter<'_>) -> Result<Option<usize>, LocusKitError> {
        self.as_ref().refresh_transferred_facts(source_id, facts, now, context, accept_derivation)
    }
    fn fact_extraction_debt_batch(
        &self, limit: usize, after_drawer_id: Option<&str>
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().fact_extraction_debt_batch(limit, after_drawer_id)
    }
    fn count_fact_extraction_debt(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_fact_extraction_debt()
    }
    fn set_subject_representation(
        &self,
        drawer_id: &str,
        subject: &str,
        pipeline_version: &str,
        generated_at: i64,
        changed_by: &str,
        reason: Option<&str>,
    ) -> Result<usize, LocusKitError> {
        self.as_ref().set_subject_representation(
            drawer_id,
            subject,
            pipeline_version,
            generated_at,
            changed_by,
            reason,
        )
    }

    fn append_encode_complete_marker(
        &self,
        drawer_id: &str,
        row_count: usize,
        unit_session_id: &str,
        completed_at: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().append_encode_complete_marker(drawer_id, row_count, unit_session_id, completed_at)
    }

    fn append_dream_cycle_marker(
        &self,
        verb: &str,
        unit_session_id: &str,
        marked_at: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().append_dream_cycle_marker(verb, unit_session_id, marked_at)
    }

    fn append_reindex_complete_marker(
        &self,
        row_count: usize,
        unit_session_id: &str,
        completed_at: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().append_reindex_complete_marker(row_count, unit_session_id, completed_at)
    }
    fn count_missing_subject(&self, pipeline_version: &str) -> Result<usize, LocusKitError> {
        self.as_ref().count_missing_subject(pipeline_version)
    }
    fn count_subject_debt(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_subject_debt()
    }
    fn subject_debt_batch(&self, limit: usize) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().subject_debt_batch(limit)
    }
    fn count_subject_debt_including(&self, pipelines: &[String]) -> Result<usize, LocusKitError> {
        self.as_ref().count_subject_debt_including(pipelines)
    }
    fn subject_debt_batch_including(
        &self,
        limit: usize,
        pipelines: &[String],
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().subject_debt_batch_including(limit, pipelines)
    }
    fn count_subject_debt_for_producer(&self, pipelines: &[String], refused_by: Option<&str>) -> Result<usize, LocusKitError> {
        self.as_ref().count_subject_debt_for_producer(pipelines, refused_by)
    }
    fn subject_debt_batch_for_producer(&self, limit: usize, pipelines: &[String], refused_by: Option<&str>) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().subject_debt_batch_for_producer(limit, pipelines, refused_by)
    }
    fn count_subject_refused(&self, pipeline_version: &str) -> Result<usize, LocusKitError> {
        self.as_ref().count_subject_refused(pipeline_version)
    }
    fn mark_subject_refused(&self, drawer_id: &str, pipeline_version: &str, reason: &str, generated_at: i64, changed_by: &str) -> Result<usize, LocusKitError> {
        self.as_ref().mark_subject_refused(drawer_id, pipeline_version, reason, generated_at, changed_by)
    }
    fn seal_expunge_audit(
        &self,
        event: &substrate_lib::verbs::AuditEvent,
    ) -> Result<(), LocusKitError> {
        self.as_ref().seal_expunge_audit(event)
    }
    fn seal_expunge_orphan_audit(
        &self,
        drawer_id: &str,
        success_event: &substrate_lib::verbs::AuditEvent,
        changed_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().seal_expunge_orphan_audit(drawer_id, success_event, changed_by, now)
    }
    fn reanchor_gated(
        &self,
        drawer_id: &str,
        to_room: Option<&str>,
        to_wing: Option<&str>,
        to_lattice: Option<crate::estate_types::LatticeAnchor>,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().reanchor_gated(drawer_id, to_room, to_wing, to_lattice, changed_by, reason, now)
    }
    fn reanchor_lattice_if(&self, drawer_id: &str,
        to_lattice: crate::estate_types::LatticeAnchor, changed_by: &str,
        reason: &str, now: i64, validation: &dyn Fn(&persistence_kit::StorageRow, &dyn persistence_kit::RowStore) -> Result<bool, persistence_kit::StorageError>) -> Result<(), LocusKitError> {
        self.as_ref().reanchor_lattice_if(drawer_id, to_lattice, changed_by, reason, now, validation)
    }
    fn add_tunnel(&self, tunnel: &Tunnel) -> Result<(), LocusKitError> {
        self.as_ref().add_tunnel(tunnel)
    }
    fn add_tunnel_audited(&self, tunnel: &Tunnel, changed_by: &str, now: i64) -> Result<Tunnel, LocusKitError> {
        self.as_ref().add_tunnel_audited(tunnel, changed_by, now)
    }
    fn draw_audit_stamp(&self, now_millis: i64) -> Result<HLC, LocusKitError> {
        self.as_ref().draw_audit_stamp(now_millis)
    }
    fn get_tunnel(&self, id: &str) -> Result<Option<Tunnel>, LocusKitError> {
        self.as_ref().get_tunnel(id)
    }
    fn tunnels_from_wing(&self, wing: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        self.as_ref().tunnels_from_wing(wing)
    }
    fn tunnels_from_wing_room(&self, wing: &str, room: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        self.as_ref().tunnels_from_wing_room(wing, room)
    }
    fn tunnels_to_wing(&self, wing: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        self.as_ref().tunnels_to_wing(wing)
    }
    fn all_tunnels(&self) -> Result<Vec<Tunnel>, LocusKitError> {
        self.as_ref().all_tunnels()
    }
    fn all_active_tunnels(&self) -> Result<Vec<Tunnel>, LocusKitError> {
        self.as_ref().all_active_tunnels()
    }
    fn active_tunnels_from_sources(&self, source_ids: &[String]) -> Result<Vec<Tunnel>, LocusKitError> {
        self.as_ref().active_tunnels_from_sources(source_ids)
    }
    fn active_tunnels_touching(
        &self,
        kinds: &[crate::tunnel_operational::TunnelKind],
        drawer_ids: &[String],
        direction: crate::tunnel::TunnelReadDirection,
    ) -> Result<Vec<Tunnel>, LocusKitError> {
        self.as_ref().active_tunnels_touching(kinds, drawer_ids, direction)
    }
    fn retire_tunnel(&self, tunnel_id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError> {
        self.as_ref().retire_tunnel(tunnel_id, changed_by, now)
    }
    fn unretire_tunnel(&self, tunnel_id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError> {
        self.as_ref().unretire_tunnel(tunnel_id, changed_by, now)
    }
    fn unretire_tunnel_audited(&self, tunnel_id: &str, changed_by: &str, now: i64) -> Result<Tunnel, LocusKitError> {
        self.as_ref().unretire_tunnel_audited(tunnel_id, changed_by, now)
    }
    fn add_kg_fact(&self, fact: &KGFact) -> Result<(), LocusKitError> {
        self.as_ref().add_kg_fact(fact)
    }
    fn withdraw_kg_fact(
        &self,
        id: &str,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().withdraw_kg_fact(id, changed_by, reason, now)
    }
    fn accept_kg_fact(&self, id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError> {
        self.as_ref().accept_kg_fact(id, changed_by, now)
    }
    fn get_kg_fact(&self, id: &str) -> Result<Option<KGFact>, LocusKitError> {
        self.as_ref().get_kg_fact(id)
    }
    fn kg_facts_for_drawer(&self, source_drawer_id: &str) -> Result<Vec<KGFact>, LocusKitError> {
        self.as_ref().kg_facts_for_drawer(source_drawer_id)
    }
    fn add_proposal(&self, proposal: &Proposal) -> Result<(), LocusKitError> {
        self.as_ref().add_proposal(proposal)
    }
    fn get_proposal(&self, id: &str) -> Result<Option<Proposal>, LocusKitError> {
        self.as_ref().get_proposal(id)
    }
    fn proposals_for_target(&self, target_row_id: &str) -> Result<Vec<Proposal>, LocusKitError> {
        self.as_ref().proposals_for_target(target_row_id)
    }
    fn add_association(&self, association: &Association) -> Result<(), LocusKitError> {
        self.as_ref().add_association(association)
    }
    fn get_association(&self, id: &str) -> Result<Option<Association>, LocusKitError> {
        self.as_ref().get_association(id)
    }
    fn associations_from(&self, wing: &str, room: &str) -> Result<Vec<Association>, LocusKitError> {
        self.as_ref().associations_from(wing, room)
    }
    fn associations_to(&self, wing: &str, room: &str) -> Result<Vec<Association>, LocusKitError> {
        self.as_ref().associations_to(wing, room)
    }
    fn add_learned_reference(&self, reference: &LearnedReference) -> Result<(), LocusKitError> {
        self.as_ref().add_learned_reference(reference)
    }
    fn get_learned_reference(&self, id: &str) -> Result<Option<LearnedReference>, LocusKitError> {
        self.as_ref().get_learned_reference(id)
    }
    fn learned_references_from_source(
        &self,
        source_catalog_id: &str,
    ) -> Result<Vec<LearnedReference>, LocusKitError> {
        self.as_ref().learned_references_from_source(source_catalog_id)
    }
    fn add_source_catalog_entry(
        &self,
        entry: &SourceCatalogEntry,
    ) -> Result<(), LocusKitError> {
        self.as_ref().add_source_catalog_entry(entry)
    }
    fn get_source_catalog_entry(
        &self,
        id: &str,
    ) -> Result<Option<SourceCatalogEntry>, LocusKitError> {
        self.as_ref().get_source_catalog_entry(id)
    }
    fn source_catalog_entry_for_handle(
        &self,
        handle: &str,
    ) -> Result<Option<SourceCatalogEntry>, LocusKitError> {
        self.as_ref().source_catalog_entry_for_handle(handle)
    }
    fn add_diary_entry(&self, entry: &DiaryEntry) -> Result<(), LocusKitError> {
        self.as_ref().add_diary_entry(entry)
    }
    fn get_diary_entry(&self, id: &str) -> Result<Option<DiaryEntry>, LocusKitError> {
        self.as_ref().get_diary_entry(id)
    }
    fn read_diary(
        &self,
        agent_name: &str,
        last_n: usize,
    ) -> Result<Vec<DiaryEntry>, LocusKitError> {
        self.as_ref().read_diary(agent_name, last_n)
    }
    fn read_diary_in_wing(
        &self,
        agent_name: &str,
        wing: &str,
        last_n: usize,
    ) -> Result<Vec<DiaryEntry>, LocusKitError> {
        self.as_ref().read_diary_in_wing(agent_name, wing, last_n)
    }
    fn insert_recall_trace(&self, item: &RecallTraceItem) -> Result<(), LocusKitError> {
        self.as_ref().insert_recall_trace(item)
    }
    fn insert_recall_traces(&self, items: &[RecallTraceItem], now: i64) -> Result<(), LocusKitError> {
        self.as_ref().insert_recall_traces(items, now)
    }
    fn get_recall_trace(&self, id: &str) -> Result<Option<RecallTraceItem>, LocusKitError> {
        self.as_ref().get_recall_trace(id)
    }
    fn recall_trace_since(&self, since: &str) -> Result<Vec<RecallTraceItem>, LocusKitError> {
        self.as_ref().recall_trace_since(since)
    }
    fn recent_recall_traces(
        &self,
        since: &str,
        now: &str,
    ) -> Result<Vec<RecallTraceItem>, LocusKitError> {
        self.as_ref().recent_recall_traces(since, now)
    }
    fn mark_recall_trace_used(&self, id: &str, now: i64) -> Result<(), LocusKitError> {
        self.as_ref().mark_recall_trace_used(id, now)
    }
    fn prune_recall_traces(&self, cutoff: &str) -> Result<usize, LocusKitError> {
        self.as_ref().prune_recall_traces(cutoff)
    }
    fn mark_recall_traces_used(
        &self,
        target: &str,
        since: &str,
        now: &str,
    ) -> Result<usize, LocusKitError> {
        self.as_ref().mark_recall_traces_used(target, since, now)
    }
    fn count_recall_traces(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_recall_traces()
    }
    fn upsert_recall_ratings(
        &self,
        ratings: &[crate::recall_rating::RecallRating],
    ) -> Result<(), LocusKitError> {
        self.as_ref().upsert_recall_ratings(ratings)
    }
    fn recall_ratings(
        &self,
        ids: &[&str],
    ) -> Result<Vec<crate::recall_rating::RecallRating>, LocusKitError> {
        self.as_ref().recall_ratings(ids)
    }
    fn audit_events_for_row(
        &self,
        row_id: &str,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        self.as_ref().audit_events_for_row(row_id)
    }
    fn audit_events(
        &self,
        after: Option<substrate_types::hlc::HLC>,
        limit: usize,
    ) -> Result<Vec<substrate_lib::verbs::AuditEvent>, LocusKitError> {
        self.as_ref().audit_events(after, limit)
    }
    fn tombstoned_rows_without_expunge_audit(&self) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.as_ref().tombstoned_rows_without_expunge_audit()
    }
    fn seal_expunge_orphan_for_sweep(
        &self,
        drawer_id: &str,
        changed_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().seal_expunge_orphan_for_sweep(drawer_id, changed_by, now)
    }
    fn list_wings(&self) -> Result<Vec<WingSummary>, LocusKitError> {
        self.as_ref().list_wings()
    }
    fn list_rooms(&self, wing: Option<&str>) -> Result<Vec<RoomSummary>, LocusKitError> {
        self.as_ref().list_rooms(wing)
    }
    fn taxonomy(&self) -> Result<Vec<WingSummary>, LocusKitError> {
        self.as_ref().taxonomy()
    }
    fn all_proposals(&self) -> Result<Vec<Proposal>, LocusKitError> {
        self.as_ref().all_proposals()
    }
    fn all_associations(&self) -> Result<Vec<Association>, LocusKitError> {
        self.as_ref().all_associations()
    }
    fn all_learned_references(&self) -> Result<Vec<LearnedReference>, LocusKitError> {
        self.as_ref().all_learned_references()
    }
    fn all_kg_facts(&self) -> Result<Vec<KGFact>, LocusKitError> {
        self.as_ref().all_kg_facts()
    }
    fn all_kg_facts_including_retired(&self) -> Result<Vec<KGFact>, LocusKitError> {
        self.as_ref().all_kg_facts_including_retired()
    }
    fn all_diary_entries(&self) -> Result<Vec<DiaryEntry>, LocusKitError> {
        self.as_ref().all_diary_entries()
    }
    fn fingerprints_captured_in(
        &self,
        start_epoch: i64,
        end_epoch: i64,
    ) -> Result<Vec<Fingerprint256>, LocusKitError> {
        self.as_ref().fingerprints_captured_in(start_epoch, end_epoch)
    }
    fn fingerprint_bit_series(
        &self,
        bit: usize,
        bucket_seconds: i64,
        bucket_count: usize,
        ending_at: i64,
    ) -> Result<Vec<bool>, LocusKitError> {
        self.as_ref()
            .fingerprint_bit_series(bit, bucket_seconds, bucket_count, ending_at)
    }
    fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
        self.as_ref().room_level_fingerprints()
    }
    fn or_in_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
        adjective: i64,
        operational: i64,
        provenance: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref()
            .or_in_container_fingerprint(wing, room, adjective, operational, provenance, now)
    }
    fn and_in_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
        operational: i64,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().and_in_container_fingerprint(wing, room, operational, now)
    }
    fn rebuild_container_fingerprints(&self, now: i64) -> Result<(), LocusKitError> {
        self.as_ref().rebuild_container_fingerprints(now)
    }
    fn get_container_fingerprint(
        &self,
        wing: &str,
        room: &str,
    ) -> Result<Option<crate::container_fingerprint_store::ContainerFingerprint>, LocusKitError>
    {
        self.as_ref().get_container_fingerprint(wing, room)
    }
    // Forwards for the methods whose trait defaults return a hard error. Without them,
    // a caller holding an `Arc<dyn DrawerStore>` would get `DatabaseUnavailable` instead
    // of reaching the concrete backend.
    fn living_successor_in_lineage(
        &self,
        lineage_id: &str,
        excluding_id: &str,
    ) -> Result<Option<String>, LocusKitError> {
        self.as_ref().living_successor_in_lineage(lineage_id, excluding_id)
    }
    fn outline_children(&self, parent_drawer_id: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        self.as_ref().outline_children(parent_drawer_id)
    }
    fn outline_ancestors(&self, drawer_id: &str) -> Result<Vec<String>, LocusKitError> {
        self.as_ref().outline_ancestors(drawer_id)
    }
    #[allow(clippy::too_many_arguments)]
    fn reparent_drawer(
        &self,
        child_id: &str,
        new_parent_id: Option<&str>,
        order_key: f64,
        wing: &str,
        room: &str,
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref()
            .reparent_drawer(child_id, new_parent_id, order_key, wing, room, added_by, now)
    }
    fn count_drawer_rows(&self) -> Result<usize, LocusKitError> {
        self.as_ref().count_drawer_rows()
    }
    fn count_status_drawers(&self) -> Result<crate::status_counts::DrawerStatusCounts, LocusKitError> {
        self.as_ref().count_status_drawers()
    }
    fn count_status_kg_facts(&self) -> Result<crate::status_counts::KGFactStatusCounts, LocusKitError> {
        self.as_ref().count_status_kg_facts()
    }
    // Vague-tier delegation: forward through the trait object.
    //
    // These four methods have DatabaseUnavailable defaults in the trait. The forwards
    // are required so that an Arc<dyn DrawerStore> wrapping a SqliteDrawerStore or
    // PostgresDrawerStore reaches the real implementation inside DrawerStoreCore. The
    // Rust autonomic governor holds Arc<dyn DrawerStore>, so consolidation sweeps and
    // vague_recall hop-2 depend on these forwards.
    fn consolidate_transactionally(
        &self,
        vague_drawer: &Drawer,
        constituent_ids: &[&str],
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().consolidate_transactionally(vague_drawer, constituent_ids, added_by, now)
    }
    fn drawers_eligible_for_consolidation(
        &self,
        older_than: i64,
        limit: usize,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.as_ref().drawers_eligible_for_consolidation(older_than, limit)
    }
    fn constituent_ids_for_vague_item(
        &self,
        vague_drawer_id: &str,
    ) -> Result<Vec<String>, LocusKitError> {
        self.as_ref().constituent_ids_for_vague_item(vague_drawer_id)
    }
    fn fold_in_transactionally(
        &self,
        vague_v2: &Drawer,
        prior_vague_id: &str,
        enlarged_constituent_ids: &[&str],
        added_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref()
            .fold_in_transactionally(vague_v2, prior_vague_id, enlarged_constituent_ids, added_by, now)
    }
    fn stamp_tunnel_adjective_bitmap(
        &self,
        tunnel_id: &str,
        adj_bitmap: i64,
    ) -> Result<(), LocusKitError> {
        self.as_ref().stamp_tunnel_adjective_bitmap(tunnel_id, adj_bitmap)
    }
    fn stamp_tunnel_review(
        &self,
        tunnel_id: &str,
        operational_bitmap: i64,
        ext: Option<&str>,
    ) -> Result<(), LocusKitError> {
        self.as_ref().stamp_tunnel_review(tunnel_id, operational_bitmap, ext)
    }
}
