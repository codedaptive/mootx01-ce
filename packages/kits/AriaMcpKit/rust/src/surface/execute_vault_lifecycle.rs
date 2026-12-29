//! `execute_vault_lifecycle`: one vault lifecycle request, run and rendered.
//!
//! Past 150 lines: one function, a match that picks each operation's tool and
//! effect and a match that renders each refusal; splitting it would need a
//! logic edit.

use super::*;

pub(super) fn execute_vault_lifecycle(
    request: VaultLifecycleRequest,
    arguments: &serde_json::Value,
    registry: &crate::estate_registry::EstateRegistry,
    ledger: &crate::vault_tools::VaultJobLedger,
    sensitivity_ledger: &crate::sensitivity_grant_ledger::SensitivityGrantLedger,
    meta: &crate::v2::render::V2ResultMeta,
    now_millis: i64,
) -> Result<serde_json::Value, JSONRPCError> {
    use crate::v2::data_mobility::{V2DataMobilityError, V2DataMobilityService};
    let service = V2DataMobilityService::new(
        SelectedVaultMobilityAuthority {
            registry,
            now_millis,
        },
        SelectedVaultMobilityLower {
            registry,
            ledger,
            live_grant: sensitivity_ledger.live_grant(now_millis),
        },
    );
    // return_id_map is read before the match consumes `request`. True only for
    // a moot_json_import that asked for it; every other reply has one block.
    let return_id_map = matches!(
        &request,
        VaultLifecycleRequest::JsonImport(request) if request.return_id_map
    );
    let (tool, effect, result) = match request {
        VaultLifecycleRequest::Reindex(request) => (
            crate::v2::data_mobility::REINDEX_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.reindex(request),
        ),
        VaultLifecycleRequest::ReclassifyFdc(request) => (
            crate::v2::data_mobility::RECLASSIFY_FDC_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.reclassify_fdc(request),
        ),
        VaultLifecycleRequest::PalaceImport(request) => (
            crate::v2::data_mobility::PALACE_IMPORT_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.palace_import(request),
        ),
        VaultLifecycleRequest::JsonImport(request) => (
            crate::v2::data_mobility::JSON_IMPORT_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.json_import(request),
        ),
        VaultLifecycleRequest::FileDataset(request) => (
            crate::v2::data_mobility::FILE_DATASET_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.file_dataset(request),
        ),
        VaultLifecycleRequest::DatasetQuery(request) => (
            crate::v2::data_mobility::DATASET_QUERY_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.dataset_query(request),
        ),
        VaultLifecycleRequest::DatasetStats(request) => (
            crate::v2::data_mobility::DATASET_STATS_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.dataset_stats(request),
        ),
        // Export writes a vault at the caller's path: a write, as the
        // mutation inventory lists it.
        VaultLifecycleRequest::Export(request) => (
            crate::v2::data_mobility::VAULT_EXPORT_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.vault_export(request),
        ),
        VaultLifecycleRequest::Import(request) => (
            crate::v2::data_mobility::VAULT_IMPORT_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.vault_import(request),
        ),
        VaultLifecycleRequest::Status(request) => (
            crate::v2::data_mobility::VAULT_STATUS_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.vault_status(request),
        ),
        VaultLifecycleRequest::Reconcile(request) => (
            crate::v2::data_mobility::VAULT_RECONCILE_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.vault_reconcile(request),
        ),
        VaultLifecycleRequest::Job(request) => (
            crate::v2::data_mobility::VAULT_JOB_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.vault_job(request),
        ),
    };
    let meta = packet_meta(meta, effect);
    match result {
        Ok(result) => {
            let route = vault_lifecycle_route::vault_lifecycle_route(&result);
            let (data, text) = route.reply(arguments, vault_lifecycle_data(result));
            let rendered = crate::v2::render::success(tool, &data, &meta, &text)
                .map_err(jsonrpc_internal)?;
            // return_id_map: append the second text block holding the id_map JSON
            // when the caller asked for it, as the structured data then does
            // (R-181); it serves text-only callers that cannot read
            // structuredContent.
            Ok(if return_id_map {
                crate::v2::render::append_id_map_block(rendered, &data)
            } else {
                rendered
            })
        },
        // The cause goes to stderr; the envelope keeps its fixed text, so no
        // path, id or estate content reaches the caller (Swift's twin logs the
        // same line for its catch-all).
        Err(V2DataMobilityError::Unavailable(cause)) => {
            eprintln!("{}", crate::v2::data_mobility::data_mobility_refused_line(tool, &cause));
            Ok(crate::v2::render::refusal(
                tool,
                &crate::v2::render::V2OperationalRefusal {
                    code: "mobility_unavailable".to_owned(),
                    message: "The requested data-mobility operation is unavailable in the selected estate.".to_owned(),
                    retryable: false,
                    recovery: None,
                },
                &meta,
            ))
        },
        // A seed file that failed to decode is the caller's argument problem:
        // the bridge's message names the offending record. Same call again
        // will not help, so `retryable` is false.
        Err(V2DataMobilityError::InvalidArgument(message)) => Ok(crate::v2::render::refusal(
            tool,
            &crate::v2::render::V2OperationalRefusal {
                code: "invalid_argument".to_owned(),
                message,
                retryable: false,
                recovery: None,
            },
            &meta,
        )),
        // Write contention or an unavailable backend: the caller gets the
        // refusal's code, message and retryability; the underlying cause goes
        // to stderr only.
        Err(V2DataMobilityError::Storage { refusal, cause }) => {
            eprintln!("{}", crate::v2::data_mobility::data_mobility_refused_line(tool, &cause));
            Ok(crate::v2::render::refusal(
                tool,
                &crate::v2::render::V2OperationalRefusal {
                    code: refusal.code.to_owned(),
                    message: refusal.message,
                    retryable: refusal.retryable,
                    recovery: None,
                },
                &meta,
            ))
        },
        // Reconcile diffs against the export manifest; without one the
        // caller's next step is an export, so the refusal says so.
        Err(V2DataMobilityError::VaultManifestMissing) => Ok(crate::v2::render::refusal(
            tool,
            &crate::v2::render::V2OperationalRefusal {
                code: "vault_manifest_missing".to_owned(),
                message: "No export manifest is available; run moot_vault_export first.".to_owned(),
                retryable: false,
                recovery: None,
            },
            &meta,
        )),
        // A learned-scorer refusal: Swift's code and wording; nothing was
        // applied, and the same call fails again.
        Err(V2DataMobilityError::Scored(refusal)) => Ok(crate::v2::render::refusal(
            tool,
            &crate::v2::render::V2OperationalRefusal {
                code: refusal.code().to_owned(),
                message: refusal.message().to_owned(),
                retryable: false,
                recovery: None,
            },
            &meta,
        )),
        Err(V2DataMobilityError::OutcomeUnverified(_)) => Ok(crate::v2::render::refusal(
            tool,
            &crate::v2::render::V2OperationalRefusal {
                code: "outcome_unverified".to_owned(),
                message: "The data-mobility outcome could not be revalidated.".to_owned(),
                retryable: true,
                recovery: None,
            },
            &meta,
        )),
    }
}
