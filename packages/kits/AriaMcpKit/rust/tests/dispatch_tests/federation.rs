// codechi:test rit
//! moot_federated_recall: default requester, grant refusal, and granted source content.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::{content_text, is_tool_error, seed_in_source};

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};

// ---------------------------------------------------------------------------
// 9. Federation — moot_federated_recall (grant-gated)
//
// These tests pin:
//   - Granted sources contribute; ungranted sources are silently skipped.
//   - No grant from any source → refused as isError:true (not a transport fault).
//   - Omitted requesterEstateID → uses default estate.
//   - Seeding a non-default estate goes through the seed_in_source helper.
//
// The tests issue grants directly at the coordinator level (there is no
// MCP grant-issue tool) using `registry.coord`.
// Grant grantee_estate_id must use the handle's estate_uuid (the
// store-manifest UUID, [u8;16]) which federated_recall compares internally.
// ---------------------------------------------------------------------------

// requesterEstateID is optional. Omitted → uses default estate (single-estate,
// no grants, so isError:true from the no-grant path).
#[test]
fn federated_search_omitted_requester_estate_id_uses_default_no_grant_error() {
    // Omitted requesterEstateID binds to the default estate. With no grants
    // issued, federated search returns isError:true (no grant from any source).
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_federated_recall",
        &args![],
    ).expect("omitted requesterEstateID must not throw transport fault");
    assert!(
        is_tool_error(&result),
        "omitted requesterEstateID (no grant) must return isError:true; got: {result:?}"
    );
}

#[test]
fn federated_search_no_grant_is_refused_as_error_result() {
    // Two estates, no grant issued. moot_federated_recall must return
    // isError:true, not throw, and must not leak the source content.
    let mut registry = EstateRegistry::new_inmemory();
    let source_estate_id = registry.register_inmemory("source");

    // Obtain the source handle for direct seeding (moot_file_memory is restricted
    // to the default estate; seed non-default estates directly).
    let requester_bytes = registry.default.handle.estate_uuid;
    let source_handle = {
        let coord = registry.coord.lock().unwrap();
        coord.handles().into_iter()
            .find(|h| h.estate_uuid != requester_bytes)
            .expect("source handle must be in coordinator")
    };
    seed_in_source(&registry, &source_handle, "secret-source-content", "test-room");

    // requesterEstateID is omitted — the default estate is used automatically.
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_federated_recall",
        &args![],
    ).expect("no-grant federated_search must not throw transport fault");
    assert!(
        is_tool_error(&result),
        "no-grant federated_search must return isError:true; got: {result:?}"
    );
    assert!(
        !content_text(&result).contains("secret-source-content"),
        "refused call must not leak source content; got: {}",
        content_text(&result)
    );
    let _ = source_estate_id; // registered estate used for test setup
}

#[test]
fn federated_search_granted_source_contributes_content() {
    // One source estate issues a whole-estate grant to the requester.
    // moot_federated_recall must succeed (isError:false) and include the
    // source's filed content in the response body.
    use genius_locus_kit::{CustodyMode, GrantLifetime, GrantOptions, GrantScope, ReSharePermission};

    let mut registry = EstateRegistry::new_inmemory();
    let source_estate_id = registry.register_inmemory_with("granted-source", EstateOpening::REGISTERED);

    // The requester is the default estate. Its handle UUID is what the grant's
    // grantee_estate_id must match (federated_recall compares by handle UUID).
    let requester_handle_uuid = uuid::Uuid::from_bytes(registry.default.handle.estate_uuid);

    // `extras` is pub(crate), so the source handle comes from
    // `EstateCoordinator::handles()`, which returns every open handle.
    let source_handle = {
        let coord = registry.coord.lock().unwrap();
        let handles = coord.handles();
        // The source is the one whose UUID is not the default's handle UUID.
        let requester_bytes = registry.default.handle.estate_uuid;
        handles.into_iter()
            .find(|h| h.estate_uuid != requester_bytes)
            .expect("source estate handle must be in the coordinator")
    };

    // Issue a whole-estate permanent grant from source to requester.
    // EstateCoordinator::INITIAL_INFERENCE_BUDGET is 1.0; its
    // BUDGET_DEBIT_PER_READ is 0.01 (about 100 reads on a fresh grant).
    {
        let opts = GrantOptions {
            grantee_estate_id: requester_handle_uuid,
            scope: GrantScope::WholeEstate,
            custody_mode: CustodyMode::Mediated,
            lifetime: GrantLifetime::Permanent,
            content_level: 0,
            re_share_permission: ReSharePermission::None,
        };
        let mut coord = registry.coord.lock().unwrap();
        let result = coord.issue_grant(&source_handle, opts, 0.0)
            .expect("grant issue must succeed");
        assert_eq!(result.grant.inference_remaining_budget, 1.0);
    }

    // Seed content directly into the source estate (moot_file_memory is restricted
    // to the default estate; non-default estates are seeded via coord).
    seed_in_source(&registry, &source_handle, "federated-content-row", "test-room");

    // Run federated search from the requester's perspective.
    // requesterEstateID is omitted — the default estate is used automatically.
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_federated_recall",
        &args![],
    ).expect("granted federated_search must not throw transport fault");
    assert!(
        is_success(&result),
        "granted federated_search must return isError:false; got: {result:?}"
    );
    assert!(
        selected_data(&result)["results"].as_array().is_some_and(|rows| rows.iter().any(|row| {
            row["subject"].as_str() == Some("federated-content-row")
        })),
        "granted source must contribute its compact subject row; got: {result:?}"
    );
    let _ = source_estate_id; // registered estate used for setup
    let _ = requester_handle_uuid; // default handle UUID used for grant
}
