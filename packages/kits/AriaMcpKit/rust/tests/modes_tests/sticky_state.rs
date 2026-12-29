// codechi:test zit
//! Sticky Recall declarations and the answer override they set (F); an unrecognized mode leaves sticky state alone.

use aria_mcp::{mode_registry::ModeDeclaration, mode_session_state::ModeSessionState};

// MARK: - F. Sticky Recall=Auto sets answer override

#[test]
fn sticky_recall_auto_sets_answer_override() {
    let state = ModeSessionState::new();
    let decl = ModeDeclaration::parse("Recall=Auto");
    state.record_call("moot_estate_status", Some(&decl));

    let answer = state.sticky_recall_answer_mode();
    assert_eq!(answer, Some("auto"), "Recall=Auto sticky should map to answer:auto");
}

#[test]
fn sticky_recall_rows_sets_answer_never() {
    let state = ModeSessionState::new();
    let decl = ModeDeclaration::parse("Recall=Rows");
    state.record_call("moot_estate_status", Some(&decl));
    assert_eq!(state.sticky_recall_answer_mode(), Some("never"));
}

#[test]
fn sticky_bare_recall_clears_variant() {
    let state = ModeSessionState::new();
    // Set variant first.
    let decl_variant = ModeDeclaration::parse("Recall=Answer");
    state.record_call("moot_estate_status", Some(&decl_variant));
    assert_eq!(state.sticky_recall_answer_mode(), Some("always"));

    // Bare Recall clears variant.
    let decl_bare = ModeDeclaration::parse("Recall");
    state.record_call("moot_estate_status", Some(&decl_bare));
    assert_eq!(state.sticky_recall_answer_mode(), None, "Bare Recall must clear variant");
}

#[test]
fn non_recall_mode_produces_no_answer_override() {
    let state = ModeSessionState::new();
    let decl = ModeDeclaration::parse("Filing");
    state.record_call("moot_estate_status", Some(&decl));
    assert_eq!(state.sticky_recall_answer_mode(), None,
               "Non-Recall mode must not set an answer override");
}

// MARK: - Unrecognized mode must not clobber valid sticky state

/// Gate: an unrecognized mode declaration is IGNORED ENTIRELY —
/// it must NOT replace a prior valid sticky declaration.
///
/// How it fails if reverted: record_call sets sticky_declaration for any recognized
/// or unrecognized mode, so "QuantumUnknown" would overwrite "Recall=Auto" and
/// the assertion fires.
#[test]
fn unknown_mode_does_not_clobber_sticky_state() {
    let state = ModeSessionState::new();

    // Declare a valid mode first.
    let valid_decl = ModeDeclaration::parse("Recall=Auto");
    state.record_call("moot_estate_status", Some(&valid_decl));
    assert_eq!(state.sticky_recall_answer_mode(), Some("auto"),
               "Valid Recall=Auto must be set as sticky");

    // Declare an unrecognized mode — must NOT overwrite the valid sticky state.
    let unknown_decl = ModeDeclaration::parse("QuantumUnknown");
    state.record_call("moot_estate_status", Some(&unknown_decl));
    assert_eq!(
        state.sticky_recall_answer_mode(), Some("auto"),
        "Valid sticky must survive an unrecognized mode declaration; \
         unrecognized modes must be IGNORED ENTIRELY (ruling W4)"
    );
}
