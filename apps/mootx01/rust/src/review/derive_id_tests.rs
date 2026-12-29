// codechi:test zut
use super::derive_id;

/// derive_id produces the known session ID for morning-single-drawer.
///
/// Input: ["session", "morning", "2026-08-23T09:00:00.000Z",
///          "sha256:88b343f61a9a4ebe4c31e08360ce8521:1"]
#[test]
fn b2_u3_session_id_derivation() {
    let id = derive_id(&[
        "session",
        "morning",
        "2026-08-23T09:00:00.000Z",
        "sha256:88b343f61a9a4ebe4c31e08360ce8521:1",
    ]);
    assert_eq!(id, "68450a7d-0df3-55c0-b6ac-6f6a1826af5a");
}
