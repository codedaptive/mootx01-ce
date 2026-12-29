// codechi:test rit
//! The `mode:` global-modifier contract (G) and the global-modifiers help text fixture.

use std::fs;
use std::path::Path;

// MARK: - G. mode: global-modifier contract (documented once)

// `mode` is a global modifier stripped at the ARIA door before decode, absent from all
// per-tool input schemas except owner operations that declare their own `mode`
// field. The grammar is documented once in the moot_help directory response under
// global_modifiers, and the session orientation payload names it.
#[test]
fn mode_arg_in_every_tool_schema() {
    use aria_mcp::v2::{
        catalog::selected_registry,
        help::{resolve_help, V2HelpRequest, GLOBAL_MODIFIERS_HELP_TEXT},
    };
    use aria_mcp::session_protocol::ARIA_SESSION_PROTOCOL;

    let registry = selected_registry();

    // Owner operations: those whose catalog input schema declares a `mode` field
    // for operational reasons (classification mode, import mode). The v2
    // global-modifier contract says ALL other operations must not carry mode in
    // their schema — mode is stripped at the ARIA door before decode.
    let allowed_owners: std::collections::HashSet<&str> = [
        "moot_reclassify_fdc",  // FDC mode: suspectOnly|all
        "moot_palace_import",   // import mode: foreground|background (json import)
        "moot_vault_import",    // import mode: foreground|background
        "moot_lens_partial_cue", // cue mode: feelsLike|aboutThis|fromThen
        "moot_recall_shaped",   // signal query mode: only (with `signal`)
    ]
    .iter()
    .copied()
    .collect();

    // Assertion 1: no operation outside the allowed owner set has mode in its schema.
    let unexpected_with_mode: Vec<&str> = registry
        .operations()
        .filter(|op| !allowed_owners.contains(op.public_name.as_str()))
        .filter(|op| {
            op.input_schema
                .get("properties")
                .and_then(|p| p.as_object())
                .map(|props| props.contains_key("mode"))
                .unwrap_or(false)
        })
        .map(|op| op.public_name.as_str())
        .collect();
    assert!(
        unexpected_with_mode.is_empty(),
        "v2 contract: only owner operations may have mode in their schema. Unexpected: {}",
        unexpected_with_mode.join(", ")
    );

    // Assertion 2: moot_help directory response carries global_modifiers naming "mode".
    let request = V2HelpRequest { intent: None, tool: None };
    let result = resolve_help(&registry, &request).expect("resolve_help must return a directory");
    let dir_value = result.as_value();
    let global_modifiers = dir_value["global_modifiers"]
        .as_str()
        .expect("moot_help directory must carry a global_modifiers key");
    assert!(
        global_modifiers.contains("mode"),
        "global_modifiers entry must describe the mode modifier"
    );
    // Gates that the help directory emits the canonical constant — not a paraphrase,
    // a truncation, or a second constant that could diverge silently. It does NOT pin
    // the constant's own content: help.rs inserts GLOBAL_MODIFIERS_HELP_TEXT verbatim,
    // so a corrupted constant moves both sides together and this assertion stays green.
    // Constant integrity is guarded separately by the fixture test below, which compares
    // GLOBAL_MODIFIERS_HELP_TEXT against Tests/Conformance/global_modifiers_help_fixture.json.
    // The two checks are complementary — delete either one and a class of corruption
    // goes undetected.
    assert_eq!(global_modifiers, GLOBAL_MODIFIERS_HELP_TEXT,
        "help directory global_modifiers must equal GLOBAL_MODIFIERS_HELP_TEXT");

    // Assertion 3: session orientation protocol names mode.
    assert!(
        ARIA_SESSION_PROTOCOL.contains("mode:"),
        "ARIA_SESSION_PROTOCOL must reference mode: so a fresh AI client knows the modifier exists"
    );
}

/// Gate: `GLOBAL_MODIFIERS_HELP_TEXT` must be byte-identical to the shared
/// fixture `Tests/Conformance/global_modifiers_help_fixture.json`.
///
/// Both ports read the same fixture, so a parity break between Swift and Rust is
/// caught here.
///
/// How it fails if reverted: any edit to `GLOBAL_MODIFIERS_HELP_TEXT` or the fixture
/// without updating both → assert fires; also fires if this port's text diverges
/// from the fixture, surfacing a parity break.
#[test]
fn modes_teachme_guide_byte_identity() {
    use aria_mcp::v2::help::GLOBAL_MODIFIERS_HELP_TEXT;

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    // CARGO_MANIFEST_DIR = .../AriaMcpKit/rust
    let fixture_path = Path::new(&manifest_dir)
        .parent()
        .unwrap()
        .join("Tests/Conformance/global_modifiers_help_fixture.json");

    let data = fs::read_to_string(&fixture_path)
        .unwrap_or_else(|e| panic!("Failed to read fixture at {}: {}", fixture_path.display(), e));

    let parsed: serde_json::Value = serde_json::from_str(&data)
        .expect("Fixture JSON must be valid");

    let expected = parsed.get("expected")
        .and_then(|v| v.as_str())
        .expect("global_modifiers_help_fixture.json must have an 'expected' string field");

    assert_eq!(
        GLOBAL_MODIFIERS_HELP_TEXT, expected,
        "GLOBAL_MODIFIERS_HELP_TEXT must be byte-identical to the shared fixture.\n         Actual length: {}\nExpected length: {}",
        GLOBAL_MODIFIERS_HELP_TEXT.len(), expected.len()
    );
}
