// codechi:test zut
/// Source-invariant: the Err handler in `run_shared_content_reclaim_if_pending`
/// must provide accurate context for the operator — referencing the inventory
/// trim and freelist state — without asserting RC-01's misleading claim.
///
/// It reads `../run_shared_content_reclaim_if_pending.rs`. `concat!` keeps each
/// asserted phrase out of this file's own text.
#[test]
fn reclaim_failure_message_names_vacuum_not_estate_unaffected() {
    let src = include_str!("../run_shared_content_reclaim_if_pending.rs");
    // Positive: Err handler must reference the inventory trim for operator context.
    assert!(
        src.contains(concat!("inventory trim", " committed")),
        "Err handler must reference the inventory trim"
    );
    // Positive: Err handler must mention freed pages on the freelist.
    assert!(
        src.contains(concat!("freelist", " until a VACUUM")),
        "Err handler must mention freed pages on the freelist"
    );
    // Negative: the old misleading RC-01 phrase must be absent from the Err handler.
    // Assertion message phrased to avoid the literal target substring.
    assert!(
        !src.contains(concat!("estate is", " unaffected")),
        "Err handler must report the reclaim failure accurately — trim has committed"
    );
}
