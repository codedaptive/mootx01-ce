//! `SelectedSurface::decode`: the selected v2 request decoder.
//!
//! Past 150 lines: one match with one arm per catalog name, each arm one typed
//! decode; splitting the match would need a logic edit.

use super::*;

impl SelectedSurface {
    /// Decode the selected v2 request after name/argument parsing and before
    /// frozen posture or session processing. Names outside the v2 catalog
    /// fail here with `METHOD_NOT_FOUND`; every name the catalog admits
    /// decodes to `Ok(Some(_))` — this never returns `Ok(None)`.
    pub(crate) fn decode(
        &self,
        name: &str,
        args: &BTreeMap<String, JsonValue>,
    ) -> Result<Option<SurfaceRequest>, JSONRPCError> {
        {
            if self.accepted_arg_keys(name).is_none() {
                return Err(unknown_tool(name));
            }
            let value = JsonValue::Object(args.clone());
            let request = match name {
                "moot_help" => SurfaceRequest::Help(
                    crate::v2::help::V2HelpRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_file_memory" => SurfaceRequest::FileMemory(
                    crate::v2::core_memory::V2FileMemoryRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_memory_search" => SurfaceRequest::MemorySearch(
                    crate::v2::core_memory::V2MemorySearchRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_memory_get" => SurfaceRequest::MemoryGet(
                    crate::v2::core_memory::V2MemoryGetRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_memory_list" => SurfaceRequest::MemoryList(
                    crate::v2::memory_list::MemoryListRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_hunt_contradictions" => SurfaceRequest::ContradictionHunt(
                    crate::v2::contradictions::V2ContradictionHuntRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_propose_contradictions" => SurfaceRequest::ContradictionProposal(
                    crate::v2::contradictions::V2ContradictionProposalRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_update_memory" => SurfaceRequest::MemoryMutation(MemoryMutationRequest::Update(
                    crate::v2::memory_mutations::V2UpdateMemoryRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_withdraw_memory" => SurfaceRequest::MemoryMutation(MemoryMutationRequest::Withdraw(
                    crate::v2::memory_mutations::V2WithdrawMemoryRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_erase_memory" => SurfaceRequest::MemoryMutation(MemoryMutationRequest::Erase(
                    crate::v2::memory_mutations::V2EraseMemoryRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_confirm_memory" => SurfaceRequest::MemoryMutation(MemoryMutationRequest::Confirm(
                    crate::v2::memory_mutations::V2ConfirmMemoryRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_move_memory" => SurfaceRequest::MemoryMutation(MemoryMutationRequest::Move(
                    crate::v2::memory_mutations::V2MoveMemoryRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_link_memories" => SurfaceRequest::MemoryMutation(MemoryMutationRequest::Link(
                    crate::v2::memory_mutations::V2LinkMemoriesRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_review_tunnel" => SurfaceRequest::MemoryMutation(MemoryMutationRequest::Review(
                    crate::v2::memory_mutations::V2ReviewTunnelRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_connection_search" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::ConnectionSearch(
                    crate::v2::knowledge_journal::V2ConnectionSearchRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_connection_map" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::ConnectionMap(
                    crate::v2::knowledge_journal::V2ConnectionMapRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_connection_proposals" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::ConnectionProposals(
                    crate::v2::knowledge_journal::V2ConnectionProposalsRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_file_fact" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::FileFact(
                    crate::v2::knowledge_journal::V2FileFactRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_fact_search" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::FactSearch(
                    crate::v2::knowledge_journal::V2FactSearchRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_retire_fact" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::RetireFact(
                    crate::v2::knowledge_journal::V2RetireFactRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_review_fact" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::ReviewFact(
                    crate::v2::knowledge_journal::V2ReviewFactRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_fact_timeline" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::FactTimeline(
                    crate::v2::knowledge_journal::V2FactTimelineRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_write_journal" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::WriteJournal(
                    crate::v2::knowledge_journal::V2WriteJournalRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_read_journal" => SurfaceRequest::KnowledgeJournal(KnowledgeJournalRequest::ReadJournal(
                    crate::v2::knowledge_journal::V2ReadJournalRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_list_lenses" => SurfaceRequest::CognitionCatalog {
                    operation: crate::v2::cognition_catalog::CognitionCatalogOperation::Lenses,
                    request: cognition_catalog_request(&value)?,
                },
                "moot_list_recipes" => SurfaceRequest::CognitionCatalog {
                    operation: crate::v2::cognition_catalog::CognitionCatalogOperation::Recipes,
                    request: cognition_catalog_request(&value)?,
                },
                "moot_recall_precise" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::RecallPrecise, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_recall_temporal" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::RecallTemporal, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_recall_connected" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::RecallConnected, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_recall_scoped" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::RecallScoped, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_recall_composed" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::RecallComposed, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_recall_shaped" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::RecallShaped, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_recall_distilled" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::RecallDistilled, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_recall_vague" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::RecallVague, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_recall_walk" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::RecallWalk, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_keystones" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensKeystones, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_constellation" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensConstellation, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_free_association" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensFreeAssociation, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_bias" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensBias, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_cohesion" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensCohesion, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_contradiction" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensContradiction, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_theme_weather" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensThemeWeather, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_latent_themes" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensLatentThemes, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_drift" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensDrift, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_trust_synthesis" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensTrustSynthesis, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_partial_cue" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensPartialCue, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_anticipate" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensAnticipate, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_node_motion" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensNodeMotion, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_successors" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensSuccessors, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_overlap" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensOverlap, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_divergence" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensDivergence, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_associations" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensAssociations, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_concepts" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensConcepts, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_apriori" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensApriori, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_moment" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensMoment, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_rhythm" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensRhythm, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_precedence" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensPrecedence, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_lens_complexity" => SurfaceRequest::Recall(crate::v2::recall_lens::V2RecallLensRequest::decode(crate::v2::recall_lens::V2RecallLensOperation::LensComplexity, &value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_synthesize" => SurfaceRequest::Synthesize(
                    crate::v2::orchestration::V2SynthesizeRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_dream" => SurfaceRequest::Dream(crate::v2::dream::V2DreamRequest::decode(&value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_migration_run" => SurfaceRequest::MigrationRun(crate::v2::orchestration::V2RunMigrationRequest::decode(&value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_migration_confirm" => SurfaceRequest::MigrationConfirm(crate::v2::orchestration::V2ConfirmMigrationRequest::decode(&value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_federated_recall" => SurfaceRequest::FederatedRecall(crate::v2::orchestration::V2FederatedSearchRequest::decode(&value).map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_estate_ping" => SurfaceRequest::EstateDiagnostics {
                    operation: crate::v2::estate_diagnostics::EstateDiagnosticsOperation::Ping,
                    request: estate_diagnostics_request(&value)?,
                },
                "moot_estate_status" => SurfaceRequest::EstateDiagnostics {
                    operation: crate::v2::estate_diagnostics::EstateDiagnosticsOperation::Status,
                    request: estate_diagnostics_request(&value)?,
                },
                "moot_estate_map" => SurfaceRequest::EstateDiagnostics {
                    operation: crate::v2::estate_diagnostics::EstateDiagnosticsOperation::Map,
                    request: estate_diagnostics_request(&value)?,
                },
                "moot_drain_status" => SurfaceRequest::EstateDiagnostics {
                    operation: crate::v2::estate_diagnostics::EstateDiagnosticsOperation::Drain,
                    request: estate_diagnostics_request(&value)?,
                },
                "moot_rebuild_status" => SurfaceRequest::EstateDiagnostics {
                    operation: crate::v2::estate_diagnostics::EstateDiagnosticsOperation::Rebuild,
                    request: estate_diagnostics_request(&value)?,
                },
                "moot_timing_report" => SurfaceRequest::EstateDiagnostics {
                    operation: crate::v2::estate_diagnostics::EstateDiagnosticsOperation::Timing,
                    request: estate_diagnostics_request(&value)?,
                },
                "moot_reindex" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::Reindex(
                    crate::v2::data_mobility::V2ReindexRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_reclassify_fdc" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::ReclassifyFdc(
                    crate::v2::data_mobility::V2ReclassifyFdcRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_palace_import" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::PalaceImport(
                    crate::v2::data_mobility::V2PalaceImportRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_json_import" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::JsonImport(
                    crate::v2::data_mobility::V2JsonImportRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_file_dataset" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::FileDataset(
                    crate::v2::data_mobility::V2FileDatasetRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_dataset_query" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::DatasetQuery(
                    crate::v2::data_mobility::V2DatasetQueryRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_dataset_stats" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::DatasetStats(
                    crate::v2::data_mobility::V2DatasetStatsRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_vault_export" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::Export(
                    crate::v2::data_mobility::V2VaultExportRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_vault_import" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::Import(
                    crate::v2::data_mobility::V2VaultImportRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_vault_status" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::Status(
                    crate::v2::data_mobility::V2VaultStatusRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_vault_reconcile" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::Reconcile(
                    crate::v2::data_mobility::V2VaultReconcileRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_vault_job" => SurfaceRequest::VaultLifecycle(VaultLifecycleRequest::Job(
                    crate::v2::data_mobility::V2VaultJobRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?)),
                "moot_memory_recall_transcript" => SurfaceRequest::TranscriptRecall(
                    crate::v2::transcript_recall::V2TranscriptRecallRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_recall_similar" => SurfaceRequest::SimilarRecall(
                    crate::v2::similar_recall::V2SimilarRecallRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                "moot_monitoring_status" => {
                    if let Some((key, _)) = args.iter().next() {
                        return Err(invalid_argument(
                            &crate::v2::codec::json_path_member(key, "$"),
                            "moot_monitoring_status is inspection-only in ARIA v2 and accepts no arguments",
                        ));
                    }
                    SurfaceRequest::MonitoringStatus
                }
                "moot_recall_effort_status" => SurfaceRequest::RecallSettingStatus(
                    crate::v2::recall_settings::V2RecallSettingStatusRequest::decode(
                        crate::v2::recall_settings::V2RecallSetting::Effort, &value)?,
                ),
                "moot_recall_effort_set" => SurfaceRequest::RecallSettingSet(
                    crate::v2::recall_settings::V2RecallSettingSetRequest::decode(
                        crate::v2::recall_settings::V2RecallSetting::Effort, &value)
                        .map_err(|error| error.into_jsonrpc_error())?,
                ),
                "moot_recall_candidate_pick_status" => SurfaceRequest::RecallSettingStatus(
                    crate::v2::recall_settings::V2RecallSettingStatusRequest::decode(
                        crate::v2::recall_settings::V2RecallSetting::CandidatePick, &value)?,
                ),
                "moot_recall_candidate_pick_set" => SurfaceRequest::RecallSettingSet(
                    crate::v2::recall_settings::V2RecallSettingSetRequest::decode(
                        crate::v2::recall_settings::V2RecallSetting::CandidatePick, &value)
                        .map_err(|error| error.into_jsonrpc_error())?,
                ),
                "moot_jev_judge_status" => SurfaceRequest::JevJudgeStatus(
                    crate::v2::jev_judge::V2JevJudgeStatusRequest::decode(&value)?,
                ),
                "moot_jev_judge_set" => SurfaceRequest::JevJudgeSet(
                    crate::v2::jev_judge::V2JevJudgeSetRequest::decode(&value)
                        .map_err(|error| error.into_jsonrpc_error())?,
                ),
                "moot_fact_quality_level_status" => SurfaceRequest::FactQualityLevelStatus(
                    crate::v2::fact_quality_level::V2FactQualityLevelStatusRequest::decode(&value)?,
                ),
                "moot_fact_quality_level_set" => SurfaceRequest::FactQualityLevelSet(
                    crate::v2::fact_quality_level::V2FactQualityLevelSetRequest::decode(&value)
                        .map_err(|error| error.into_jsonrpc_error())?,
                ),
                "moot_monitoring_set" => SurfaceRequest::MonitoringSet(
                    crate::v2::monitoring_set::V2MonitoringSetRequest::decode(&value)
                        .map_err(crate::v2::codec::V2InvalidArgument::into_jsonrpc_error)?),
                _ => unreachable!("selected catalog admitted an unknown v2 operation"),
            };
            Ok(Some(request))
        }

    }
}
