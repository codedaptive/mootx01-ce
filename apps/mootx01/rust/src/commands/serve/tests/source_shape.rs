// codechi:test rit
//! commands/serve/tests/source_shape.rs — serve's source-shape guards, which read serve.rs's text
//! and, for the guards that cover all of serve, the text of the files in serve/ too.

use super::support::serve_production_text;

/// Source-shape guard: `EstateOpenPosture::resolve_with_key_origin` is called exactly once, inside
/// `runtime_estate_for_record`. The served estate and every mount both reach the
/// posture through that helper, and the in-memory arm of `run` never does.
///
/// Anchors on `if in_memory {` and `RuntimeEstate::InMemory {` (the in-memory arm),
/// and on the helper's own `fn` line and closing brace, so the resolve must sit in
/// the helper's body and not merely somewhere in the file. The call count and the
/// retired-form check read serve.rs and the files in serve/.
#[test]
fn resolve_is_inside_the_record_helper_and_not_the_in_memory_arm() {
    let source = include_str!("../../serve.rs");
    let prod = &source[..source
        .find("#[cfg(test)]\nmod tests")
        .expect("tests module marker not found in serve.rs")];
    let in_memory_start = prod.find("if in_memory {").expect("if in_memory { not found");
    let in_memory_variant = prod
        .find("RuntimeEstate::InMemory {")
        .expect("RuntimeEstate::InMemory { not found");
    let helper_start = prod
        .find("fn runtime_estate_for_record(")
        .expect("fn runtime_estate_for_record( not found");
    let helper_end = helper_start
        + prod[helper_start..]
            .find("\n}\n")
            .expect("runtime_estate_for_record has no closing brace at column zero");
    let resolve_pos = prod
        .find("EstateOpenPosture::resolve_with_key_origin(")
        .expect("EstateOpenPosture::resolve_with_key_origin( not found");
    assert!(
        in_memory_start < in_memory_variant,
        "if in_memory {{ ({in_memory_start}) must precede RuntimeEstate::InMemory {{ ({in_memory_variant})"
    );
    assert!(
        helper_start <= resolve_pos && resolve_pos < helper_end,
        "EstateOpenPosture::resolve_with_key_origin( ({resolve_pos}) must sit inside runtime_estate_for_record ({helper_start}..{helper_end})"
    );
    assert!(
        prod[helper_start..helper_end].contains("match &record.backend {"),
        "the helper matches on the record's backend before the SQLite arm resolves"
    );
    assert!(
        !prod[in_memory_start..in_memory_variant].contains("runtime_estate_for_record("),
        "the in-memory arm must not reach runtime_estate_for_record"
    );
    assert!(
        prod[in_memory_variant..].contains("runtime_estate_for_record("),
        "the served estate's on-disk arm reaches runtime_estate_for_record after the in-memory arm"
    );
    let whole = serve_production_text();
    assert_eq!(
        whole.matches("EstateOpenPosture::resolve_with_key_origin(").count(),
        1,
        "exactly one call to EstateOpenPosture::resolve_with_key_origin in serve's production code"
    );
    // The retired one-value form must not survive in production code. Its
    // literal appears only in serve's tests, which `whole` excludes.
    assert_eq!(
        whole.matches("EstateOpenPosture::resolve(").count(),
        0,
        "serve's production code must not call the retired EstateOpenPosture::resolve( form"
    );
}

/// Source-shape guard: inside `runtime_estate_for_record`, the pending-encryption notice is named
/// after the posture resolves and before the SQLite arm builds its
/// `RuntimeEstate::Sqlite`, so it is printed before the estate is handed to the
/// runtime. `serve` runs until it is stopped, so a binary test cannot reach this
/// line; the formatting is unit-tested in `commands/pending_notice_line_tests.rs`.
#[test]
fn pending_notice_is_named_after_the_posture_and_before_the_runtime_estate() {
    let source = include_str!("../../serve.rs");
    let prod = &source[..source
        .find("#[cfg(test)]\nmod tests")
        .expect("tests module marker not found in serve.rs")];
    let helper_start = prod
        .find("fn runtime_estate_for_record(")
        .expect("fn runtime_estate_for_record( not found");
    let helper = &prod[helper_start..];
    let resolve_pos = helper
        .find("EstateOpenPosture::resolve_with_key_origin(")
        .expect("EstateOpenPosture::resolve_with_key_origin( not found");
    let notice_pos = helper
        .find("pending_notice_line(\"serve\"")
        .expect("the serve pending notice is not in runtime_estate_for_record");
    let runtime_pos = helper.find("RuntimeEstate::Sqlite {").expect("RuntimeEstate::Sqlite { not found");
    assert!(
        resolve_pos < notice_pos,
        "the notice ({notice_pos}) must follow EstateOpenPosture::resolve_with_key_origin( ({resolve_pos})"
    );
    assert!(
        notice_pos < runtime_pos,
        "the notice ({notice_pos}) must precede RuntimeEstate::Sqlite {{ ({runtime_pos})"
    );
}

/// Source-shape guard: serve's own code never names the estate manifest
/// refresh, so an in-memory serve writes nothing into the estate directory.
/// (An on-disk serve and its mounts refresh inside aria_mcp's
/// `ServerConfig::for_estate`, which this guard does not read.)
/// The assertions scan serve.rs and serve/ for direct references to
/// the refresh module, the Swift type name, or `refresh_current_manifest`.
#[test]
fn serve_never_refreshes_the_manifest() {
    let prod = serve_production_text();
    assert!(
        !prod.contains("manifest_refresh"),
        "serve's production code must not reference manifest_refresh; \
         the Swift port's in-memory guard matches this"
    );
    assert!(
        !prod.contains("EstateManifestRefresh"),
        "serve's production code must not reference EstateManifestRefresh; \
         the Swift port's in-memory guard matches this"
    );
    assert!(
        !prod.contains("refresh_current_manifest"),
        "serve must not call refresh_current_manifest; ServerConfig::for_estate owns the refresh"
    );
}
