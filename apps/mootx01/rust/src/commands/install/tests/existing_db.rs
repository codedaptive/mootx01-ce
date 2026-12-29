// codechi:test rit
use super::super::*;
use super::support::*;
use crate::test_support::ScratchDir;
use genius_locus_kit::EstateRecord;

// ── existing-database decision matrix ───────────────────────────────
// Every destructive branch must require an explicit human 'yes' or the
// --replace-db --yes automation pair; the implicit non-interactive
// default must change nothing.

#[test]
fn no_flag_non_interactive_is_untouched() {
    let d = decide_existing_db(None, false, false, never, never);
    assert!(matches!(d, DbDecision::Untouched(_)));
}

#[test]
fn no_flag_yes_non_interactive_is_still_untouched() {
    // --yes alone must not pick a disposition for existing data.
    let d = decide_existing_db(None, true, false, never, never);
    assert!(matches!(d, DbDecision::Untouched(_)));
}

#[test]
fn reuse_flag_needs_no_confirmation() {
    let d = decide_existing_db(Some(ExistingDbArg::Reuse), false, false, never, never);
    assert_eq!(d, DbDecision::Reuse);
}

#[test]
fn replace_flag_with_yes_replaces() {
    let d = decide_existing_db(Some(ExistingDbArg::Replace), true, false, never, never);
    assert_eq!(d, DbDecision::Replace);
}

#[test]
fn replace_flag_non_interactive_without_yes_is_untouched() {
    let d = decide_existing_db(Some(ExistingDbArg::Replace), false, false, never, never);
    assert!(matches!(d, DbDecision::Untouched(_)));
}

#[test]
fn replace_flag_interactive_requires_typed_yes() {
    let d = decide_existing_db(Some(ExistingDbArg::Replace), false, true, never, || false);
    assert_eq!(d, DbDecision::Aborted);
    let d = decide_existing_db(Some(ExistingDbArg::Replace), false, true, never, || true);
    assert_eq!(d, DbDecision::Replace);
}

#[test]
fn interactive_prompt_reuse_and_replace_paths() {
    let d = decide_existing_db(None, false, true, || false, never);
    assert_eq!(d, DbDecision::Reuse);
    let d = decide_existing_db(None, false, true, || true, || true);
    assert_eq!(d, DbDecision::Replace);
    let d = decide_existing_db(None, false, true, || true, || false);
    assert_eq!(d, DbDecision::Aborted);
}

// Security: under --yes with no explicit flag the prompt is never shown — the
// prompt's default (reuse, non-destructive) is taken, so a wrapper that
// runs `install --yes` with a TTY attached cannot block, and replace is
// unreachable without the explicit --replace-db flag. The typed
// destruction confirmation is skipped ONLY on the explicit
// --replace-db --yes automation path.
#[test]
fn yes_answers_prompt_with_default_reuse() {
    // --yes + no flag + interactive: reuse, without ever prompting.
    let d = decide_existing_db(None, true, true, never, never);
    assert_eq!(d, DbDecision::Reuse, "--yes must take the non-destructive default without prompting");
    // The explicit-flag path is unchanged: --replace-db --yes skips confirm.
    let d = decide_existing_db(Some(ExistingDbArg::Replace), true, true, never, never);
    assert_eq!(d, DbDecision::Replace);
    // Explicit --replace-db WITHOUT --yes still gates on the typed
    // confirmation (destruction is never a silent default).
    let d = decide_existing_db(Some(ExistingDbArg::Replace), false, true, never, || false);
    assert_eq!(d, DbDecision::Aborted);
}

#[test]
fn estate_detection_is_the_record_database_file() {
    let data = ScratchDir::new("mootx01-dbdetect");
    let record = EstateRecord::new("default", data.join("databases").join("default"));
    assert!(!estate_exists(&record.database_path()));
    std::fs::create_dir_all(&record.directory).unwrap();
    std::fs::write(record.database_path(), b"x").unwrap();
    assert!(estate_exists(&record.database_path()));
}
