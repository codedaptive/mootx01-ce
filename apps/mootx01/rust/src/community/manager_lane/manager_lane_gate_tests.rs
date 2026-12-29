// codechi:test rit
use super::*;
use crate::community::manager_lane::in_memory_verifier_store::InMemoryVerifierStore;
use crate::community::manager_lane::manager_lane_test_support::*;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn gate_constants() {
    assert_eq!(ManagerLaneGate::EXCHANGE_LIFETIME_SECONDS, 30);
    assert_eq!(ManagerLaneGate::MAXIMUM_OPEN_EXCHANGES, 16);
    assert_eq!(ManagerLaneGate::TOKEN_IDLE_SECONDS, 1800);
    assert_eq!(ManagerLaneGate::TOKEN_LIFETIME_SECONDS, 43_200);
    assert_eq!(ManagerLaneGate::MAXIMUM_LIVE_TOKENS, 8);
    assert_eq!(ManagerLaneGate::CLIENT_NONCE_MINIMUM_BYTES, 18);
    assert_eq!(ManagerLaneGate::SERVER_NONCE_BYTES, 18);
    assert_eq!(ManagerLaneGate::EXCHANGE_ID_BYTES, 16);
    assert_eq!(ManagerLaneGate::TOKEN_BYTES, 32);
}

#[test]
fn draw_refuses_a_short_draw_and_cuts_a_long_one() {
    let gate = ManagerLaneGate::new(Arc::new(InMemoryVerifierStore::default()), 1,
        Arc::new(|| UNIX_EPOCH), Arc::new(|n| vec![9; n + 2]));
    assert_eq!(gate.draw(3), Ok(vec![9, 9, 9]));
    let short = ManagerLaneGate::new(Arc::new(InMemoryVerifierStore::default()), 1,
        Arc::new(|| UNIX_EPOCH), Arc::new(|_| vec![9; 2]));
    assert_eq!(short.draw(3), Err(ManagerLaneRefusal::Unavailable));
}

fn locked_at_1000() -> ManagerLaneThrottle {
    let mut throttle = ManagerLaneThrottle::default();
    for _ in 0..5 { throttle.record_failure(UNIX_EPOCH + Duration::from_secs(1000)); }
    throttle
}

#[test]
fn throttled_seconds_round_up() {
    let now = UNIX_EPOCH + Duration::from_millis(1_000_500);
    assert_eq!(ManagerLaneGate::refuse_if_throttled(&locked_at_1000(), now),
        Err(ManagerLaneRefusal::Throttled { retry_after_seconds: 30 }));
    let now = UNIX_EPOCH + Duration::from_millis(1_029_999);
    assert_eq!(ManagerLaneGate::refuse_if_throttled(&locked_at_1000(), now),
        Err(ManagerLaneRefusal::Throttled { retry_after_seconds: 1 }));
    let now = UNIX_EPOCH + Duration::from_secs(1030);
    assert_eq!(ManagerLaneGate::refuse_if_throttled(&locked_at_1000(), now), Ok(()));
}

/// A clock moved back after the lockout began leaves more than 900 seconds;
/// the answer is capped at 900, as Swift caps it.
#[test]
fn throttled_seconds_are_capped_at_900() {
    let now = UNIX_EPOCH + Duration::from_secs(10);
    assert_eq!(ManagerLaneGate::refuse_if_throttled(&locked_at_1000(), now),
        Err(ManagerLaneRefusal::Throttled { retry_after_seconds: 900 }));
}

/// The scripted draws make the setup code "1111111111" (draw 1) and the
/// token base64url of 32 bytes of 4 (draw 4); neither may appear in Debug.
#[test]
fn debug_output_carries_no_secret() {
    let (gate, _) = test_gate();
    set_password(&gate, PASSWORD);
    let first = gate.start_exchange(&first_message()).unwrap();
    let final_message = client_final(&first.server_first, PASSWORD);
    let first_debug = format!("{first:?}");
    let result = gate.finish_exchange(&first.exchange, &final_message).unwrap();
    assert_eq!(result.token, "BAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQ");
    assert_eq!(format!("{gate:?}"), "ManagerLaneGate { iterations: 1, .. }");
    assert_eq!(format!("{result:?}"), "ServerFinal { expires_in: 1800, .. }");
    assert_eq!(first_debug, "ServerFirst { .. }");
    assert_eq!(format!("{:?}", verifier(PASSWORD)), concat!(
        "ManagerLaneVerifier { algorithm: \"scram-sha-256\", iterations: 1, ",
        "salt_bytes: 16, stored_key_bytes: 32, server_key_bytes: 32 }"));
}
