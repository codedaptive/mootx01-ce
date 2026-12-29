// codechi:test rit
//! commands/dream/tests.rs — tests of the dream command's log line and session id.

use super::alpha_cycle_log_line;
use super::mint_dream_session_id::mint_dream_session_id;
use super::refresh_manifest_after_open::refresh_manifest_after_open;
use aria_mcp::dream_runner::DreamRunResult;
use support::assert_contract_form;

mod support;

/// Rust twin of Swift `DreamAlphaLogLineTests.alphaCycleLogLineReportsDreamedTunnelPairs`.
#[test]
fn alpha_cycle_log_line_reports_dreamed_tunnel_pairs() {
    let result = DreamRunResult {
        cycle_ran: true,
        proposals_emitted: 5,
        candidates_considered: 11,
        dreamed_tunnel_pairs: 3,
        suppressed_duplicates: 2,
        theta_ran: false,
        theta_proposals_emitted: 7,
    };

    assert_eq!(
        alpha_cycle_log_line(&result, "dream-log-fixture"),
        "mootx01 dream: REM-ALPHA cycle complete — 3 dreamed tunnel pair(s), 11 candidate(s) considered, 2 suppressed for estate 'dream-log-fixture'"
    );
}

/// R-149: the minted id is lowercase 8-4-4-4-12 and differs between two
/// mints. Rust twin of Swift
/// `DreamSessionIDTests.mintedIDHasContractFormAndIsFresh`.
#[test]
fn minted_id_has_contract_form_and_is_fresh() {
    let first = mint_dream_session_id();
    let second = mint_dream_session_id();

    assert_contract_form("first", &first);
    assert_contract_form("second", &second);
    assert_ne!(first, second, "two mints must return different ids; both were {first:?}");
}

#[test]
fn refresh_manifest_after_open_writes_without_admission_and_honours_the_declaration() {
    use genius_locus_kit::{EstateCatalog, EstateManifestEncryption, EstateRecord};
    let mut failures = Vec::new();
    for (name, declaration, expected) in [
        ("absent manifest, undeclared", None, EstateManifestEncryption::Plaintext),
        ("declared off", Some(EstateManifestEncryption::Off), EstateManifestEncryption::Off),
    ] {
        let root = tempfile::tempdir().unwrap();
        let record = EstateRecord::new("work", root.path().join("work"));
        let outcome = refresh_manifest_after_open(
            &record, EstateManifestEncryption::Plaintext, declaration, 1_700_000_000.0);
        let written = EstateCatalog::read_manifest(&record).map(|manifest| manifest.encryption);
        if outcome != Ok(()) || written != Ok(expected) {
            failures.push(format!("{name}: expected {expected:?}, got {outcome:?} and {written:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
