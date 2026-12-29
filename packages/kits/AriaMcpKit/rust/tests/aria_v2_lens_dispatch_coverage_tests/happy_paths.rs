// codechi:test rit
use serde_json::json;

use super::support::{dispatch_and_unwrap, make_dispatcher, tools_call};

// ---------------------------------------------------------------------------
// Happy paths — 6 operations that succeed with an empty estate
// ---------------------------------------------------------------------------

/// moot_lens_anticipate dispatches through the v2 surface and returns the
/// typed actions shape.
///
/// `targetKind` is required by the ANTICIPATE grammar.  With an empty estate,
/// `run_anticipate` returns an empty predictions list; `project_data` wraps it
/// in `data.actions = []`, which is non-null and discriminates against a stub.
#[test]
fn lens_anticipate_dispatches_through_v2_surface_and_returns_actions_shape() {
    let dispatcher = make_dispatcher();
    let request = tools_call("moot_lens_anticipate", json!({ "targetKind": "prose" }));
    let result = dispatch_and_unwrap(&dispatcher, request);

    assert_eq!(
        result["isError"],
        json!(false),
        "moot_lens_anticipate must succeed; got: {result:?}"
    );
    // structuredContent.tool carries the operation name if and only if the
    // request reached execute_recall and was rendered through render::success.
    assert_eq!(
        result["structuredContent"]["tool"],
        "moot_lens_anticipate",
        "structuredContent.tool must be moot_lens_anticipate; got: {result:?}"
    );
    // data.actions is always present from project_data, even when empty.
    assert!(
        !result["structuredContent"]["data"]["actions"].is_null(),
        "structuredContent.data must carry actions key; got: {result:?}"
    );
}

/// moot_lens_bias dispatches through the v2 surface and returns the typed bias
/// shape.
///
/// No required args (BIAS grammar, required is empty).  With an empty estate,
/// `run_bias` returns an empty report; `project_data` always emits all four
/// array keys (`biasedFor`, `biasedAgainst`, `dismissal`, `learned`).
#[test]
fn lens_bias_dispatches_through_v2_surface_and_returns_bias_shape() {
    let dispatcher = make_dispatcher();
    let request = tools_call("moot_lens_bias", json!({}));
    let result = dispatch_and_unwrap(&dispatcher, request);

    assert_eq!(
        result["isError"],
        json!(false),
        "moot_lens_bias must succeed; got: {result:?}"
    );
    assert_eq!(
        result["structuredContent"]["tool"],
        "moot_lens_bias",
        "structuredContent.tool must be moot_lens_bias; got: {result:?}"
    );
    // biasedFor is always present from project_data, even as [].
    assert!(
        !result["structuredContent"]["data"]["biasedFor"].is_null(),
        "structuredContent.data must carry biasedFor key; got: {result:?}"
    );
}

/// moot_lens_constellation dispatches through the v2 surface and returns the
/// typed communities shape.
///
/// `wing` is required by the WING grammar.  With an empty estate,
/// `run_constellation` returns an empty communities list; `project_data` wraps
/// it in `data.communities = []`, which is non-null.
#[test]
fn lens_constellation_dispatches_through_v2_surface_and_returns_communities_shape() {
    let dispatcher = make_dispatcher();
    let request = tools_call("moot_lens_constellation", json!({ "wing": "work" }));
    let result = dispatch_and_unwrap(&dispatcher, request);

    assert_eq!(
        result["isError"],
        json!(false),
        "moot_lens_constellation must succeed; got: {result:?}"
    );
    assert_eq!(
        result["structuredContent"]["tool"],
        "moot_lens_constellation",
        "structuredContent.tool must be moot_lens_constellation; got: {result:?}"
    );
    // communities is always present from project_data, even as [].
    assert!(
        !result["structuredContent"]["data"]["communities"].is_null(),
        "structuredContent.data must carry communities key; got: {result:?}"
    );
}

/// moot_lens_drift dispatches through the v2 surface and returns the typed
/// drift shape.
///
/// `splitAt` is required by the DRIFT grammar (ISO 8601 string).  With an
/// empty estate, `run_drift` produces `before_count=0, after_count=0`; these
/// are integers (not null) in `data`.
#[test]
fn lens_drift_dispatches_through_v2_surface_and_returns_drift_shape() {
    let dispatcher = make_dispatcher();
    let request = tools_call(
        "moot_lens_drift",
        json!({ "splitAt": "2026-01-01T00:00:00Z" }),
    );
    let result = dispatch_and_unwrap(&dispatcher, request);

    assert_eq!(
        result["isError"],
        json!(false),
        "moot_lens_drift must succeed; got: {result:?}"
    );
    assert_eq!(
        result["structuredContent"]["tool"],
        "moot_lens_drift",
        "structuredContent.tool must be moot_lens_drift; got: {result:?}"
    );
    // beforeCount and afterCount are the scalar keys in structuredContent.data.
    assert!(
        !result["structuredContent"]["data"]["beforeCount"].is_null(),
        "structuredContent.data must carry beforeCount key; got: {result:?}"
    );
    assert!(
        !result["structuredContent"]["data"]["afterCount"].is_null(),
        "structuredContent.data must carry afterCount key; got: {result:?}"
    );
}

/// moot_lens_latent_themes dispatches through the v2 surface and returns the
/// typed latent-themes shape.
///
/// No required args (ESTATE grammar, required is empty).  `project_data`
/// always emits `data.k` and `data.loadings`; with an empty estate these are
/// 0 and [] respectively — non-null and discriminating.
#[test]
fn lens_latent_themes_dispatches_through_v2_surface_and_returns_latent_shape() {
    let dispatcher = make_dispatcher();
    let request = tools_call("moot_lens_latent_themes", json!({}));
    let result = dispatch_and_unwrap(&dispatcher, request);

    assert_eq!(
        result["isError"],
        json!(false),
        "moot_lens_latent_themes must succeed; got: {result:?}"
    );
    assert_eq!(
        result["structuredContent"]["tool"],
        "moot_lens_latent_themes",
        "structuredContent.tool must be moot_lens_latent_themes; got: {result:?}"
    );
    // k is always emitted by project_data for LensLatentThemes.
    assert!(
        !result["structuredContent"]["data"]["k"].is_null(),
        "structuredContent.data must carry k key; got: {result:?}"
    );
}

/// moot_lens_rhythm dispatches through the v2 surface and returns the typed
/// rhythm shape.
///
/// All four args are required by the RHYTHM grammar: `bit`, `bucketSeconds`,
/// `bucketCount`, `endingAt`.  With an empty estate, `run_rhythm_from_estate`
/// returns `bucket_count = bucketCount` and `periods = []`; both are non-null.
#[test]
fn lens_rhythm_dispatches_through_v2_surface_and_returns_rhythm_shape() {
    let dispatcher = make_dispatcher();
    let request = tools_call(
        "moot_lens_rhythm",
        json!({
            "bit": "1",
            "bucketSeconds": "86400",
            "bucketCount": "32",
            "endingAt": "2026-12-31T23:59:59Z"
        }),
    );
    let result = dispatch_and_unwrap(&dispatcher, request);

    assert_eq!(
        result["isError"],
        json!(false),
        "moot_lens_rhythm must succeed; got: {result:?}"
    );
    assert_eq!(
        result["structuredContent"]["tool"],
        "moot_lens_rhythm",
        "structuredContent.tool must be moot_lens_rhythm; got: {result:?}"
    );
    // bucketCount is always emitted by project_data for LensRhythm.
    assert!(
        !result["structuredContent"]["data"]["bucketCount"].is_null(),
        "structuredContent.data must carry bucketCount key; got: {result:?}"
    );
}
