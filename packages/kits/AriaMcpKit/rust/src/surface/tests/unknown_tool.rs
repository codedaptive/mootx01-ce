// codechi:test zut
//! Unit tests for `unknown_tool`, the one error both unknown-tool sites raise.

use crate::surface::*;

/// Both unknown-tool sites (`decode` and the dispatcher's safety net,
/// which no catalog name reaches) raise this one error; a long name is
/// capped at 64 scalars.
#[test]
fn unknown_tool_caps_the_echoed_name() {
    let error = unknown_tool(&"t".repeat(100));
    assert_eq!(error.code, JSONRPCErrorCode::METHOD_NOT_FOUND);
    assert_eq!(error.message, format!("Unknown tool: {}…", "t".repeat(64)));
}
