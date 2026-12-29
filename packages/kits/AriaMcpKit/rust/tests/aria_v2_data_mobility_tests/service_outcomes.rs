// codechi:test rit
use serving_lib::JsonValue;
use aria_mcp::v2::data_mobility::*;

use super::support::{arguments, uuid, Authority, Lower, ESTATE, JOB};

#[test]
fn typed_service_uses_stable_identity_and_revalidates_before_release() {
    let service = V2DataMobilityService::new(Authority::default(), Lower::new());
    let result = service.reindex(V2ReindexRequest { estate_id: Some(uuid(ESTATE)), ..Default::default() }).unwrap();
    assert_eq!(result, V2DataMobilityResult::Reindex(V2ReindexState::Running));
    assert_eq!(V2DataMobilityOperation::Reindex.tool_name(), REINDEX_TOOL);

    let failed = V2DataMobilityService::new(Authority { fail_revalidate: true, ..Authority::default() }, Lower::new())
        .vault_export(V2VaultExportRequest { vault_path: "/tmp/vault".to_owned(), scope: None, estate_id: None });
    assert_eq!(failed, Err(V2DataMobilityError::OutcomeUnverified(V2DataMobilityOperation::VaultExport)));
}

#[test]
fn reconcile_maps_missing_manifest_and_unavailable_distinctly() {
    for (lower_error, expected) in [
        (V2VaultReconcileLowerError::ManifestMissing, V2DataMobilityError::VaultManifestMissing),
        (V2VaultReconcileLowerError::Unavailable("manifest unreadable".to_owned()), V2DataMobilityError::Unavailable("manifest unreadable".to_owned())),
    ] {
        let service = V2DataMobilityService::new(Authority::default(), Lower { reconcile_error: Some(lower_error), ..Lower::new() });
        let request = V2VaultReconcileRequest::decode(&arguments([
            ("vaultPath", JsonValue::String("/vault".to_owned())),
        ])).unwrap();
        assert_eq!(service.vault_reconcile(request), Err(expected));
    }
}

#[test]
fn unknown_vault_job_is_an_operational_refusal_not_an_existence_oracle() {
    let service = V2DataMobilityService::new(Authority::default(), Lower { deny_job: true, ..Lower::new() });
    let result = service.vault_job(V2VaultJobRequest { job_id: uuid(JOB) });
    assert_eq!(result, Err(V2DataMobilityError::Unavailable("unknown vault job".to_owned())));
}

#[test]
fn vault_terminal_receipt_keeps_the_minted_job_uuid_and_export_evidence() {
    let service = V2DataMobilityService::new(Authority::default(), Lower::new());
    let result = service.vault_job(V2VaultJobRequest { job_id: uuid(JOB) }).unwrap();
    let V2DataMobilityResult::VaultJob(job) = result else { panic!("expected vault job") };
    assert_eq!(job.job_id, uuid(JOB));
    assert_eq!(job.status, "complete");
    assert_eq!(job.terminal, Some(V2VaultJobTerminal::Exported {
        note_count: 3,
        exported_at: "2026-09-08T00:00:00Z".to_owned(),
    }));
}

#[test]
fn data_mobility_refused_line_matches_the_swift_line() {
    let verb_error = vault_kit::VaultKitError::VerbError("x".to_owned()).to_string();
    for (tool, cause, expected) in [
        ("moot_json_import", verb_error.as_str(), "[aria-mcp] moot_json_import refused: VaultKit verb error: x"),
        ("moot_vault_job", "unknown vault job 7", "[aria-mcp] moot_vault_job refused: unknown vault job 7"),
    ] {
        assert_eq!(data_mobility_refused_line(tool, cause), expected, "{tool}");
    }
}
