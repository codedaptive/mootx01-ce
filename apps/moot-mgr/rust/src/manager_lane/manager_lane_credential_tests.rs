// codechi:test zit
use super::manager_lane_credential::ManagerLaneCredential;
use super::manager_lane_keys::ManagerLaneKeys;

#[test]
fn debug_redacts_credential() {
    let credential = ManagerLaneCredential {
        salt: vec![7; 16], iterations: 600_000,
        keys: ManagerLaneKeys { client_key: [1; 32], stored_key: [2; 32], server_key: [3; 32] },
    };
    assert_eq!(format!("{credential:?}"), "ManagerLaneCredential(<redacted>)");
}
