//! Selected ARIA v2 public-surface facade.
//!
//! The selected v2 catalog is the only surface. Its decoder, stable operation
//! identity, policy effect, typed operation, and projection live together in
//! this module, one item per file under `surface/`. This file holds only the module
//! list, the re-exports and the imports its child modules take through `use super::*`,
//! and runs past the 150-line limit for those lines alone.

#[cfg(test)] mod execute_memory_mutation_under_tests;
#[cfg(test)] mod knowledge_journal_outcome_tests;
mod execute_memory_mutation_under;
mod knowledge_journal_outcome;
mod render_knowledge_journal;
#[cfg(test)]
mod render_knowledge_journal_tests;

pub(crate) use execute_memory_mutation_under::execute_memory_mutation_under;
pub(crate) use knowledge_journal_outcome::knowledge_journal_outcome;
pub(crate) use render_knowledge_journal::render_knowledge_journal;

use std::collections::BTreeMap;

use std::path::Path;

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use serde_json::json;
use serde::Serialize;
use uuid::Uuid;

use serving_lib::{JSONRPCError, JsonValue};

use serving_lib::JSONRPCErrorCode;
use crate::monitoring_control::MonitoringControl;
use crate::v2::jsonrpc_internal::jsonrpc_internal;

mod knowledge_journal_route;
mod memory_mutation_reply;
mod reply_route;
mod vault_lifecycle_route;

mod orchestration_unavailable_message;
mod readable_drawer;
mod resolve_memory_with_proposal;
mod selected_surface;
mod selected_surface_impl;
mod selected_surface_decode;
mod surface_request;
mod memory_mutation_request;
mod knowledge_journal_request;
mod vault_lifecycle_request;
mod fixed_v2_clock;
mod fixed_v2_clock_v2_memory_clock;
mod selected_v2_authorization;
mod selected_v2_authorization_v2_memory_authorization;
mod unknown_tool;
mod core_memory_estate_refusal;
mod execute;
mod run_memory_mutation;
mod selected_vault_mobility_authority;
mod selected_vault_mobility_authority_v2_data_mobility_authority;
mod selected_vault_mobility_lower;
mod selected_vault_mobility_lower_impl;
mod selected_vault_mobility_lower_data_mobility_lower;
mod execute_vault_lifecycle;
mod vault_lifecycle_data;
mod execute_knowledge_journal;
mod knowledge_journal_data;
mod epoch_millis_to_rfc3339;
mod cognition_catalog_request;
mod execute_cognition_catalog;
mod execute_synthesize;
mod selected_dream_authority;
mod selected_dream_authority_v2_dream_authority;
mod execute_dream;
mod execute_migration_run;
mod execute_migration_confirm;
mod execute_federated_recall;
mod render_orchestration;
mod execute_recall;
mod recall_unavailable_refusal;
mod recall_argument_refusal;
mod estate_diagnostics_request;
mod execute_estate_diagnostics;
mod execute_memory_list;
mod contradiction_binding;
mod contradiction_refusal;
mod execute_contradiction_hunt;
mod execute_contradiction_proposal;
mod selected_memory_list_authority;
mod selected_memory_list_authority_impl;
mod selected_memory_list_authority_memory_list_authorization_authority;
mod selected_memory_list_estate_id;
mod selected_memory_mutation_authority;
mod selected_memory_mutation_authority_impl;
mod selected_memory_mutation_authority_v2_memory_mutation_authority;
mod selected_knowledge_journal_authority;
mod selected_knowledge_journal_authority_v2_knowledge_journal_authority;
mod packet_meta;
mod render_monitoring_status;
mod invalid_argument;

pub(crate) use selected_surface::SelectedSurface;
pub(crate) use surface_request::SurfaceRequest;
pub(crate) use memory_mutation_request::MemoryMutationRequest;
pub(crate) use knowledge_journal_request::KnowledgeJournalRequest;
pub(crate) use vault_lifecycle_request::VaultLifecycleRequest;
pub(crate) use fixed_v2_clock::FixedV2Clock;
pub(crate) use selected_v2_authorization::SelectedV2Authorization;
pub(crate) use unknown_tool::unknown_tool;
pub(crate) use execute::execute;
pub(crate) use epoch_millis_to_rfc3339::epoch_millis_to_rfc3339;
pub(crate) use execute_cognition_catalog::execute_cognition_catalog;
pub(crate) use execute_recall::execute_recall;
pub(crate) use execute_estate_diagnostics::execute_estate_diagnostics;
pub(crate) use execute_memory_list::execute_memory_list;
use core_memory_estate_refusal::core_memory_estate_refusal;
use run_memory_mutation::run_memory_mutation;
use selected_vault_mobility_authority::SelectedVaultMobilityAuthority;
use selected_vault_mobility_lower::SelectedVaultMobilityLower;
use execute_vault_lifecycle::execute_vault_lifecycle;
use vault_lifecycle_data::vault_lifecycle_data;
use execute_knowledge_journal::execute_knowledge_journal;
use knowledge_journal_data::knowledge_journal_data;
use cognition_catalog_request::cognition_catalog_request;
use execute_synthesize::execute_synthesize;
use selected_dream_authority::SelectedDreamAuthority;
use execute_dream::execute_dream;
use execute_migration_run::execute_migration_run;
use execute_migration_confirm::execute_migration_confirm;
use execute_federated_recall::execute_federated_recall;
use render_orchestration::render_orchestration;
use recall_unavailable_refusal::recall_unavailable_refusal;
use recall_argument_refusal::recall_argument_refusal;
use estate_diagnostics_request::estate_diagnostics_request;
use contradiction_binding::contradiction_binding;
use contradiction_refusal::contradiction_refusal;
use execute_contradiction_hunt::execute_contradiction_hunt;
use execute_contradiction_proposal::execute_contradiction_proposal;
use selected_memory_list_authority::SelectedMemoryListAuthority;
use selected_memory_list_estate_id::selected_memory_list_estate_id;
use selected_memory_mutation_authority::SelectedMemoryMutationAuthority;
use selected_knowledge_journal_authority::SelectedKnowledgeJournalAuthority;
use packet_meta::packet_meta;
use render_monitoring_status::render_monitoring_status;
use invalid_argument::invalid_argument;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod live_reply_text_parity_private_tests;
