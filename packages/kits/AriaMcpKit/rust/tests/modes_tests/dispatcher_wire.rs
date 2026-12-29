// codechi:test zit
//! Dispatcher wire text: one `hint:` for an unknown mode (H), the answer:never default (I0), and the sticky Recall=Auto end-to-end path (I).

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};

use super::support::{response_text, tools_call_response};

fn make_dispatcher() -> Dispatcher {
    Dispatcher::new(EstateRegistry::new_inmemory_bare(), "ARIA_MCP_Rust", "test", "test-serial", None)
}

// MARK: - H. Dispatcher wire-text: exactly one "hint:" for unknown mode

/// Gate: unknown mode → wire text must NOT contain "hint: hint:" double prefix.
///
/// The `unknown_hint()` text carries no "hint: " prefix; `append_hint_to_result`
/// adds it once, so the wire never shows "hint: hint: mode ...".
///
/// Note: the static ARIA protocol block itself contains "hint:" in the line
///   "— Watch for hint: lines in responses …"
/// so the total count of "hint:" in the response is 2 when the prefix is added
/// once (1 from the protocol block + 1 from the unknown-mode hint line). A
/// double prefix would produce 3 (protocol block + "hint: hint: …"). The test asserts
/// absence of the double prefix rather than a fixed count.
///
/// How it fails if reverted: unknown_hint() returns "hint: …", dispatcher wraps
/// it as "hint: hint: …" — the double prefix appears and contains() returns true.
#[test]
fn unknown_mode_wire_text_has_no_double_hint_prefix() {
    let dispatcher = make_dispatcher();
    // Use moot_estate_status with an unknown mode arg — the cheapest call that
    // goes through the full dispatcher (mode decode → dispatch → hint append).
    let response = tools_call_response(
        &dispatcher,
        "moot_estate_status",
        serde_json::json!({ "mode": "QuantumNonExistentMode" }),
    );
    let text = response_text(&response);
    // The response must contain at least one "hint:" (from the appended unknown-mode line).
    assert!(text.contains("hint:"), "wire text must contain a hint for unknown mode; got: {text}");
    // The double-prefix bug produces "hint: hint: …" — assert it is absent.
    assert!(
        !text.contains("hint: hint:"),
        "wire text must NOT contain double 'hint: hint:' prefix — \
         unknown_hint() must return bare text, not 'hint:'-prefixed text. \
         wire text:\n{text}"
    );
    // The hint must mention the unknown mode name so we know a hint was actually appended.
    assert!(
        text.contains("QuantumNonExistentMode"),
        "wire text must mention the unknown mode name in the appended hint; got: {text}"
    );
}

// MARK: - I0. answer:never with no mode declared: same shape as pre-modes default

/// Gate: explicit `answer:"never"` and no-arg call both produce a response that
/// contains "found" or "memories" in the text (the row-listing path) and does NOT
/// contain an "answer:" synthesis block header. This ensures the answer:never fast
/// path is stable and that the default (no sticky mode set) behaves identically.
///
/// How it fails if reverted: if the no-arg call path accidentally synthesises
/// (returning an "answer: ..." block), the second assertion fires.
#[test]
fn answer_never_with_no_mode_is_unchanged() {
    let dispatcher = make_dispatcher();

    // Call with explicit answer:"never" — no mode arg.
    let response_explicit = tools_call_response(
        &dispatcher,
        "moot_memory_search",
        serde_json::json!({ "query": "test query", "answer": "never" }),
    );
    let text_explicit = response_text(&response_explicit);

    // Call with no answer arg and no mode — same "never" default applies.
    let response_default = tools_call_response(
        &dispatcher,
        "moot_memory_search",
        serde_json::json!({ "query": "test query" }),
    );
    let text_default = response_text(&response_default);

    // Both should contain the row-listing header (not an answer: synthesis block).
    assert!(
        text_explicit.contains("found") || text_explicit.contains("memories"),
        "answer:never explicit call must return row-listing header; got: {text_explicit}"
    );
    assert!(
        text_default.contains("found") || text_default.contains("memories"),
        "no-arg call must return row-listing header; got: {text_default}"
    );
    // Neither should contain an "answer:" synthesis block header.
    assert!(
        !text_explicit.contains("answer:"),
        "answer:never must NOT produce an answer: synthesis block; got: {text_explicit}"
    );
    assert!(
        !text_default.contains("answer:"),
        "no-arg default must NOT produce an answer: synthesis block; got: {text_default}"
    );
}

// MARK: - I. Sticky recall e2e: Recall=Auto on call 1 → moot_memory_search call 2 inherits auto

/// Gate: Call 1 declares mode:"Recall=Auto"; call 2 is moot_memory_search with
/// NO mode/answer arg; the sticky auto path must reach the packager and emit
/// the `signals:` line (which the never fast path never produces).
///
/// Fixture: a BARE
/// estate (`new_inmemory_bare`: no charter hints, no Corpus, no VectorStore),
/// one memory filed with the required `location` argument. With 1 hit:
/// m1=1.0, m3=1.0 → confidence >= INTERMEDIATE → answer_block is Some →
/// `signals:` line is emitted. The never fast path skips gate computation
/// entirely — no `signals:`.
///
/// Discrimination: the seed reply is asserted (`filed memory`), so a seed that
/// does not land (a missing `location` returns a JSON-RPC error and an empty
/// estate, which yields 0 hits and no `signals:` on every path) fails here
/// and not as a vacuous packager verdict. The served-style registry
/// (`new_inmemory`) is not used on purpose: its seven charter hints join the
/// result at a flat score with the dense lane dark, and the gate reads WEAK
/// in both ports on that shape (m3 = 0).
#[test]
fn sticky_recall_auto_e2e_dispatcher() {
    let dispatcher = Dispatcher::new(
        EstateRegistry::new_inmemory_bare(),
        "ARIA_MCP_Rust",
        "test",
        "test-serial",
        None,
    );

    // Seed one memory so the estate is non-empty. Required for the packager to
    // compute confidence and emit the signals: line on the auto path.
    let seed = tools_call_response(
        &dispatcher,
        "moot_file_memory",
        serde_json::json!({
            "content": "sticky recall auto test memory — alpha bravo charlie",
            "subject": "sticky e2e seed",
            "location": "default"
        }),
    );
    let seed_text = response_text(&seed);
    assert!(
        seed_text.contains("filed memory"),
        "the seed must land before the search is meaningful; got: {seed:?}"
    );

    // Call 1: declare Recall=Auto via moot_estate_status (side-effect free).
    let _call1 = tools_call_response(
        &dispatcher,
        "moot_estate_status",
        serde_json::json!({ "mode": "Recall=Auto" }),
    );

    // Verify sticky state is set correctly after the mode declaration.
    assert_eq!(
        dispatcher.sticky_recall_answer_mode_for_test(),
        Some("auto"),
        "Recall=Auto on call 1 must set sticky answer mode to 'auto'"
    );

    // Call 2: moot_memory_search with NO mode/answer arg. The dispatcher injects
    // answer:"auto" from sticky state before
    // dispatching; the packager's gate fires on the 1-hit result and appends
    // a signals: line.
    let response2 = tools_call_response(
        &dispatcher,
        "moot_memory_search",
        serde_json::json!({ "query": "sticky e2e dispatch test" }),
    );
    let text2 = response_text(&response2);
    // The signals: line is produced by the auto/always gate path only.
    // Its presence proves the sticky injection reached the packager.
    assert!(
        text2.contains("signals:"),
        "moot_memory_search with sticky Recall=Auto must emit signals: \
         (packager gate path — fails if sticky injection is reverted or \
         the seed memory is removed); got: {text2}"
    );
    // The line shape is moot_memory_search's, byte for byte on this
    // fixture: one hit gives margin 1.0, lane agreement from the union
    // profile, dense spread 1.0 (single-hit rule) and containment false
    // (the Rust port composes no answer text).
    assert!(
        text2.contains("signals: margin=1.0 lane_agreement=") && text2.contains(" dense_spread=1.0 containment=false"),
        "signals line must carry the Swift field names and shortest-form doubles; got: {text2}"
    );
    assert!(
        text2.contains("confidence: intermediate"),
        "confidence line must carry the level name (Swift rawValue); got: {text2}"
    );
}
