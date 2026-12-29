use super::*;

/// Execute one typed selected-surface request against direct typed services.
/// `arguments` is the call's argument object, as decoded into `request`: the
/// write replies' confirmation builders read omission from it.
pub(crate) fn execute(
    selected_surface: &SelectedSurface,
    posture: crate::estate_posture::EstatePosture,
    request: SurfaceRequest,
    arguments: &serde_json::Value,
    registry: &crate::estate_registry::EstateRegistry,
    sensitivity_ledger: &crate::sensitivity_grant_ledger::SensitivityGrantLedger,
    surfaced_recall_ledger: &crate::surfaced_recall_ledger::SurfacedRecallLedger,
    vault_ledger: &crate::vault_tools::VaultJobLedger,
    monitoring_control: Option<&dyn MonitoringControl>,
    build_id: &str,
    now_millis: i64,
    reference_expansion_limits: context_distill_lib::complete_content::ReferenceExpansionLimits,
    version_skew: &str,
    update_advisory: Option<&crate::dispatcher::UpdateAdvisoryProvider>,
) -> Result<serde_json::Value, JSONRPCError> {
    let meta = crate::v2::render::V2ResultMeta::incomplete(
        build_id,
        selected_surface.capability_digest(),
        crate::v2::operation::V2OperationEffect::Read,
    );
    let service = crate::v2::estate_memory::EstateV2MemoryService::new(registry, posture);
    let clock = FixedV2Clock(now_millis);
    let authorization = SelectedV2Authorization;
    let dependencies = crate::v2::core_memory::V2CoreMemoryDependencies {
        service: &service,
        authorization: &authorization,
        clock: &clock,
        reference_expansion_limits,
        sensitivity_ledger,
        surfaced_recall_ledger,
        caller_identity: &registry.server_identity,
        meta: meta.clone(),
    };
    match request {
        SurfaceRequest::Help(help_request) => {
            match crate::v2::help::resolve_help(selected_surface.registry(), &help_request) {
                Some(help) => crate::v2::render::success(
                    "moot_help", &help.as_value(), &meta,
                    "ARIA v2 help returned the exact currently callable operation set.",
                ).map_err(jsonrpc_internal),
                None => Ok(crate::v2::render::refusal("moot_help", &crate::v2::render::V2OperationalRefusal {
                    code: "unknown_operation".to_owned(), message: "No callable ARIA v2 operation matched that help request.".to_owned(), retryable: false,
                    recovery: Some(serde_json::json!({"tool":"moot_help","arguments":{}})),
                }, &meta)),
            }
        }
        SurfaceRequest::FileMemory(request) => {
            let write_meta = packet_meta(&meta, crate::v2::operation::V2OperationEffect::Write);
            if let Some(refusal) = core_memory_estate_refusal(
                request.estate_id, registry, crate::v2::core_memory::FILE_MEMORY_TOOL, &write_meta,
            ) {
                return Ok(refusal);
            }
            crate::v2::core_memory::execute_file_memory(request, arguments, &dependencies)
        },
        SurfaceRequest::MemorySearch(request) => {
            if let Some(refusal) = core_memory_estate_refusal(
                request.estate_id, registry, crate::v2::core_memory::MEMORY_SEARCH_TOOL, &meta,
            ) {
                return Ok(refusal);
            }
            crate::v2::core_memory::execute_memory_search(request, &dependencies)
        },
        SurfaceRequest::MemoryGet(request) => {
            if let Some(refusal) = core_memory_estate_refusal(
                request.estate_id, registry, crate::v2::core_memory::MEMORY_GET_TOOL, &meta,
            ) {
                return Ok(refusal);
            }
            crate::v2::core_memory::execute_memory_get(request, &dependencies)
        },
        SurfaceRequest::MemoryList(request) =>
            execute_memory_list(request, registry, &selected_surface.memory_list_cursors, &meta, now_millis),
        SurfaceRequest::ContradictionHunt(request) =>
            execute_contradiction_hunt(request, arguments, registry, &selected_surface.contradiction_analyses, &meta, now_millis),
        SurfaceRequest::ContradictionProposal(request) =>
            execute_contradiction_proposal(request, arguments, registry, &selected_surface.contradiction_analyses, &meta, now_millis),
        SurfaceRequest::MemoryMutation(request) =>
            run_memory_mutation(request, arguments, registry, &meta, now_millis, posture, surfaced_recall_ledger, sensitivity_ledger),
        SurfaceRequest::KnowledgeJournal(request) =>
            execute_knowledge_journal(request, arguments, registry, sensitivity_ledger, &meta, now_millis),
        SurfaceRequest::CognitionCatalog { operation, request } => execute_cognition_catalog(
            operation, request,
            selected_surface.registry().operations()
                .map(|descriptor| descriptor.public_name.clone())
                .collect(),
            registry, &meta),
        SurfaceRequest::Recall(request) => execute_recall(
            request, registry, &meta, now_millis,
            sensitivity_ledger.ceiling_sensitivity(now_millis), None, reference_expansion_limits),
        SurfaceRequest::Synthesize(request) => execute_synthesize(request, registry, &meta, now_millis),
        SurfaceRequest::Dream(request) => execute_dream(request, arguments, registry, &meta, now_millis),
        SurfaceRequest::MigrationRun(request) => execute_migration_run(request, arguments, registry, &meta, now_millis),
        SurfaceRequest::MigrationConfirm(request) => execute_migration_confirm(request, arguments, registry, &meta, now_millis),
        SurfaceRequest::FederatedRecall(request) => execute_federated_recall(request, arguments, registry, &meta, now_millis),
        SurfaceRequest::EstateDiagnostics { operation, request } =>
            execute_estate_diagnostics(operation, request, registry, build_id, now_millis, version_skew, update_advisory, &meta),
        SurfaceRequest::VaultLifecycle(request) =>
            execute_vault_lifecycle(request, arguments, registry, vault_ledger, sensitivity_ledger, &meta, now_millis),
        SurfaceRequest::TranscriptRecall(request) =>
            crate::v2::transcript_recall::execute(request, registry, &meta, now_millis,
                sensitivity_ledger.live_grant(now_millis)),
        SurfaceRequest::SimilarRecall(request) =>
            crate::v2::similar_recall::execute(request, registry, &meta, now_millis,
                sensitivity_ledger.ceiling_sensitivity(now_millis)
                    .unwrap_or(locus_kit::adjectives::AdjectiveSensitivity::Elevated)),
        SurfaceRequest::MonitoringSet(request) => {
            let write_meta = packet_meta(&meta, crate::v2::operation::V2OperationEffect::Write);
            crate::v2::monitoring_set::execute(request, monitoring_control, &write_meta)
        }
        SurfaceRequest::RecallSettingStatus(request) => {
            let read_meta = packet_meta(&meta, crate::v2::operation::V2OperationEffect::Read);
            crate::v2::recall_settings::execute_status(request, registry, &read_meta)
        }
        SurfaceRequest::RecallSettingSet(request) => {
            let write_meta = packet_meta(&meta, crate::v2::operation::V2OperationEffect::Write);
            crate::v2::recall_settings::execute_set(request, arguments, registry, &write_meta)
        }
        SurfaceRequest::JevJudgeStatus(request) => {
            let read_meta = packet_meta(&meta, crate::v2::operation::V2OperationEffect::Read);
            crate::v2::jev_judge::execute_status(request, registry, &read_meta)
        }
        SurfaceRequest::JevJudgeSet(request) => {
            let write_meta = packet_meta(&meta, crate::v2::operation::V2OperationEffect::Write);
            crate::v2::jev_judge::execute_set(request, arguments, registry, &write_meta)
        }
        SurfaceRequest::FactQualityLevelStatus(request) => {
            let read_meta = packet_meta(&meta, crate::v2::operation::V2OperationEffect::Read);
            crate::v2::fact_quality_level::execute_status(request, registry, &read_meta)
        }
        SurfaceRequest::FactQualityLevelSet(request) => {
            let write_meta = packet_meta(&meta, crate::v2::operation::V2OperationEffect::Write);
            crate::v2::fact_quality_level::execute_set(request, arguments, registry, &write_meta)
        }
        SurfaceRequest::MonitoringStatus => {
            let monitoring = match monitoring_control.and_then(|control| control.read()) {
                Some(true) => "enabled",
                Some(false) => "disabled",
                None => "unavailable",
            };
            Ok(render_monitoring_status(monitoring, &meta))
        }
    }
}
