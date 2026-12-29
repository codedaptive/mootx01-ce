// codechi:test rit
//! Errors at the MCP boundary: `moot_file_memory` with an empty location
//! carries the actionable reason, no Rust type name and no enum-case prefix.

use std::collections::BTreeMap;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JsonValue, JSONRPCErrorCode};

use crate::test_support::SelectedV2Session;

// ---------------------------------------------------------------------------
// Error message quality — no internal Rust type names at the boundary
// ---------------------------------------------------------------------------

/// Filing a memory with an empty `location` string produces an actionable
/// error that contains the failing reason ("room must not be empty") but
/// does NOT contain the internal Rust type name `UnderlyingEstateFailure`.
#[test]
fn empty_location_error_contains_reason_not_rust_type_name() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    let a = args![
        "content"  => "some content",
        "subject"  => "some content",
        "location" => ""           // empty room — estate rejects this
    ];
    let error = session
        .call("moot_file_memory", &a)
        .expect_err("empty location must produce an invalid-argument transport fault");
    assert_eq!(error.code, JSONRPCErrorCode::INVALID_PARAMS);
    let msg = error.data.as_ref()
        .and_then(|data| data["message"].as_str())
        .unwrap_or(&error.message);

    assert!(
        !msg.contains("UnderlyingEstateFailure"),
        "error message must not leak 'UnderlyingEstateFailure'; got: {msg}"
    );
    assert!(
        !msg.contains("VerbDispatchError"),
        "error message must not leak 'VerbDispatchError'; got: {msg}"
    );

    assert!(
        msg.contains("must not be empty"),
        "error message must contain the actionable non-empty reason; got: {msg}"
    );
}

// ---------------------------------------------------------------------------
// strip_enum_prefix: internal enum-case prefixes like "InvalidContent: " must
// not appear in user-facing error messages.
// ---------------------------------------------------------------------------

/// An empty location error must NOT expose "InvalidContent:" in the message.
///
/// The raw substrate reason is "InvalidContent: room must not be empty"; the
/// `strip_enum_prefix` helper in `interface_tools.rs` strips the
/// "InvalidContent: " prefix so the user sees "capture failed: room must not
/// be empty".
#[test]
fn empty_location_error_does_not_expose_invalid_content_prefix() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    let a = args![
        "content"  => "some content",
        "subject"  => "some content",
        "location" => ""   // empty room triggers InvalidContent from substrate
    ];
    let error = session
        .call("moot_file_memory", &a)
        .expect_err("empty location must produce an invalid-argument transport fault");
    assert_eq!(error.code, JSONRPCErrorCode::INVALID_PARAMS);
    let msg = error.data.as_ref()
        .and_then(|data| data["message"].as_str())
        .unwrap_or(&error.message);

    assert!(
        !msg.contains("InvalidContent:"),
        "error message must not expose 'InvalidContent:' prefix; got: {msg}"
    );

    // Must still contain the actionable reason (the stripping only removes the prefix).
    assert!(
        msg.contains("must not be empty"),
        "error message must retain the actionable non-empty reason; got: {msg}"
    );
}
