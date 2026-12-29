// codechi:test zit
//! Twin of Swift `EstatePosture+FrozenRefusalTests`.

use super::EstatePosture;

#[test]
fn frozen_refusal_refuses_only_the_refused_set_when_frozen() {
    let rows: [(EstatePosture, &str, Option<&str>); 3] = [
        (
            EstatePosture::Frozen,
            "moot_erase_memory",
            Some("estate is frozen (serve --frozen): moot_erase_memory is a mutating tool and was refused"),
        ),
        (EstatePosture::Frozen, "moot_memory_search", None),
        (EstatePosture::Live, "moot_erase_memory", None),
    ];
    for (posture, tool, expected_message) in rows {
        let refusal = posture.frozen_refusal(tool);
        match (refusal, expected_message) {
            (Some(refusal), Some(message)) => {
                assert_eq!(refusal.code, "estate_frozen", "{posture:?} {tool}");
                assert_eq!(refusal.message, message, "{posture:?} {tool}");
                assert!(!refusal.retryable, "{posture:?} {tool}");
                assert!(refusal.recovery.is_none(), "{posture:?} {tool}");
            }
            (None, None) => {}
            (refusal, _) => panic!("{posture:?} {tool}: unexpected {refusal:?}"),
        }
    }
}
