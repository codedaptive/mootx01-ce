use super::*;

pub(super) fn sample() -> KGFact {
    KGFact::new(
        "f-1".to_string(),
        "alice".to_string(),
        "livesIn".to_string(),
        "berlin".to_string(),
        "d-1".to_string(),
        1_700_000_000,
    )
}
