// codechi:test zit
use super::sessions::Sessions;
use uuid::Uuid;

#[test]
fn session_is_bound_to_the_first_estate() {
    let sessions = Sessions::new();
    let session_id = Uuid::from_u128(1);
    assert!(sessions.admit(session_id, Uuid::from_u128(2)).is_some());
    assert!(sessions.admit(session_id, Uuid::from_u128(2)).is_some());
    assert!(sessions.admit(session_id, Uuid::from_u128(3)).is_none());
}

#[test]
fn sixty_fifth_session_evicts_the_oldest_estate_binding() {
    let sessions = Sessions::new();
    for id in 1..=64 {
        assert!(sessions.admit(Uuid::from_u128(id), Uuid::from_u128(100)).is_some());
    }
    assert!(sessions.admit(Uuid::from_u128(65), Uuid::from_u128(100)).is_some());
    assert!(sessions.admit(Uuid::from_u128(2), Uuid::from_u128(101)).is_none());
    assert!(sessions.admit(Uuid::from_u128(1), Uuid::from_u128(101)).is_some());
}
