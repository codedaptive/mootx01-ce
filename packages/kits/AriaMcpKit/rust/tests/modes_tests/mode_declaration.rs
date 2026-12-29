// codechi:test zit
//! Mode declaration parsing: unknown names and variants fail open (A, B), recognized names and variants (C).

use aria_mcp::mode_registry::{ModeDeclaration, MootMode, RecallVariant};

// MARK: - A. Unknown mode name: fail-open

#[test]
fn unknown_mode_name_is_fail_open() {
    // Here we test ModeDeclaration directly.
    let decl = ModeDeclaration::parse("Quantum");
    assert!(decl.recognized_mode().is_none(), "Unknown mode should not be recognized");
    let hint = decl.unknown_hint();
    assert!(hint.is_some(), "Unknown mode should produce a hint");
    let hint_text = hint.unwrap();
    assert!(hint_text.contains("Quantum"), "Hint should mention the unknown mode name");
    // The bare message must NOT contain a "hint:" prefix — the dispatcher's
    // append_hint_to_result adds the prefix when embedding in wire text.
    // Embedding a pre-prefixed string causes double "hint: hint: …" on the wire.
    assert!(!hint_text.starts_with("hint:"), "unknown_hint must return bare text, not 'hint:'-prefixed text");
}

// MARK: - B. Unknown variant: fail-open

#[test]
fn unknown_variant_is_fail_open() {
    let decl = ModeDeclaration::parse("Recall=Telepathy");
    assert_eq!(decl.recognized_mode(), Some(MootMode::Recall), "Recall should be recognized");
    assert!(decl.recognized_recall_variant().is_none(), "Unknown variant should not be recognized");
    let hint = decl.unknown_hint();
    assert!(hint.is_some(), "Unknown variant should produce a hint");
    assert!(hint.unwrap().contains("Telepathy"), "Hint should mention the unknown variant");
}

// MARK: - C. ModeDeclaration parsing

#[test]
fn mode_declaration_parse_bare_name() {
    let decl = ModeDeclaration::parse("Recall");
    assert_eq!(decl.mode_name, "Recall");
    assert!(decl.variant.is_none());
    assert_eq!(decl.recognized_mode(), Some(MootMode::Recall));
    assert!(decl.recognized_recall_variant().is_none(), "Bare name clears variant");
    assert!(decl.unknown_hint().is_none(), "Bare recognized name produces no hint");
}

#[test]
fn mode_declaration_parse_recall_auto() {
    let decl = ModeDeclaration::parse("Recall=Auto");
    assert_eq!(decl.mode_name, "Recall");
    assert_eq!(decl.variant.as_deref(), Some("Auto"));
    assert_eq!(decl.recognized_recall_variant(), Some(RecallVariant::Auto));
    assert!(decl.unknown_hint().is_none(), "Recognized variant produces no hint");
}

#[test]
fn mode_declaration_parse_recall_rows() {
    let decl = ModeDeclaration::parse("Recall=Rows");
    assert_eq!(decl.recognized_recall_variant(), Some(RecallVariant::Rows));
    assert_eq!(decl.recognized_recall_variant().unwrap().answer_mode_raw_value(), "never");
}

#[test]
fn mode_declaration_parse_recall_answer() {
    let decl = ModeDeclaration::parse("Recall=Answer");
    assert_eq!(decl.recognized_recall_variant(), Some(RecallVariant::Answer));
    assert_eq!(decl.recognized_recall_variant().unwrap().answer_mode_raw_value(), "always");
}

#[test]
fn all_five_modes_recognized() {
    for (raw, expected) in &[
        ("Recall", MootMode::Recall),
        ("Filing", MootMode::Filing),
        ("Lenses", MootMode::Lenses),
        ("Vault", MootMode::Vault),
        ("Curator", MootMode::Curator),
    ] {
        let decl = ModeDeclaration::parse(raw);
        assert_eq!(decl.recognized_mode().as_ref(), Some(expected),
                   "Mode {} should be recognized", raw);
    }
}
