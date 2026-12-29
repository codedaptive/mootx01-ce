// codechi:test zit
use crate::cli::{Command, parse};

fn p(s: &[&str]) -> Result<Command, crate::cli::UsageError> {
    let v: Vec<String> = s.iter().map(|x| x.to_string()).collect();
    parse(&v)
}

// ── CLI parse tests ──────────────────────────────────────────────────────

#[test]
fn codex_memory_doctor_parses() {
    assert_eq!(p(&["codex-memory", "doctor"]).unwrap(), Command::CodexMemoryDoctor);
}

#[test]
fn codex_memory_import_chronicle_defaults() {
    assert_eq!(
        p(&["codex-memory", "import-chronicle"]).unwrap(),
        Command::CodexMemoryImportChronicle { yes: false }
    );
}

#[test]
fn codex_memory_import_chronicle_with_yes() {
    assert_eq!(
        p(&["codex-memory", "import-chronicle", "--yes"]).unwrap(),
        Command::CodexMemoryImportChronicle { yes: true }
    );
}

#[test]
fn codex_memory_import_chronicle_short_yes() {
    assert_eq!(
        p(&["codex-memory", "import-chronicle", "-y"]).unwrap(),
        Command::CodexMemoryImportChronicle { yes: true }
    );
}

#[test]
fn codex_memory_no_subcommand_is_error() {
    assert!(p(&["codex-memory"]).is_err());
}

#[test]
fn codex_memory_unknown_subcommand_is_error() {
    assert!(p(&["codex-memory", "frobnicate"]).is_err());
}

#[test]
fn codex_memory_doctor_with_trailing_arg_is_error() {
    assert!(p(&["codex-memory", "doctor", "extra"]).is_err());
}

#[test]
fn codex_memory_import_chronicle_unknown_flag_is_error() {
    assert!(p(&["codex-memory", "import-chronicle", "--nope"]).is_err());
}
