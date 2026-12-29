// codechi:test zut
use serde_json::json;

use super::support::{dispatch_and_unwrap, make_dispatcher, tools_call};

// ---------------------------------------------------------------------------
// Contracted refusal — moot_lens_overlap
// ---------------------------------------------------------------------------

/// moot_lens_overlap with an unregistered comparison_estate_id returns
/// isError:true with code "lens_unavailable" through the v2 surface, as the
/// contract requires (Interface § 8.1, moot_lens_overlap Errors).
///
/// The single-estate dispatcher created by make_dispatcher() has no registered
/// peer. CoordinatorRecallLensLower::comparison_handle() searches the
/// registered peers for the supplied UUID and returns Err(()) when it is
/// absent. execute_recall maps Err(()) to a V2OperationalRefusal with code
/// "lens_unavailable", wrapped in isError:true. A registered peer is read in
/// aria_v2_lens_comparison_peers_tests.rs.
///
/// Discrimination: a stub handler short-circuiting before execute_recall would
/// produce a JSON-RPC protocol "error" (caught by dispatch_and_unwrap), or
/// return isError:false, or carry a different error code — all three would fail.
#[test]
fn lens_overlap_unregistered_comparison_estate_is_lens_unavailable_refusal() {
    let dispatcher = make_dispatcher();
    // A random UUID that is not registered in the single-estate coordinator.
    // The v2 grammar (COMPARISON) admits it as a UUID field without -32602.
    let request = tools_call(
        "moot_lens_overlap",
        json!({ "comparison_estate_id": "11111111-1111-1111-1111-111111111111" }),
    );
    let result = dispatch_and_unwrap(&dispatcher, request);

    // Tool-level refusal: isError:true inside a result (not a protocol error).
    // Reaching this line proves decoding accepted "comparison_estate_id": a
    // rejection would be a JSON-RPC error (-32602), which dispatch_and_unwrap panics on.
    assert_eq!(
        result["isError"],
        json!(true),
        "overlap with unregistered comparison_estate_id must be isError:true; got: {result:?}"
    );
    // lens_unavailable is the specific code set by execute_recall when the lower
    // returns Err(()). Any other code (e.g. estate_unavailable, method_not_found)
    // means a different code path ran — and must be investigated.
    assert_eq!(
        result["structuredContent"]["error"]["code"],
        "lens_unavailable",
        "refusal code must be lens_unavailable; got: {result:?}"
    );
}
