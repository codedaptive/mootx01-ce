// codechi:test zut
// The drain-lane detail carries a blocked source's reason.

use super::FactExtractionWorkStatus;

/// A blocked source's reason (a model that loaded on no unit, say) is in
/// the detail; without one the detail is unchanged.
#[test]
fn the_blocked_reason_is_in_the_detail() {
    let mut status = FactExtractionWorkStatus { blocked: 1, ..Default::default() };
    let plain = status.detail();
    assert!(plain.ends_with("blocked: 1, rejected: 0, not applicable: 0, empty: 0"));
    status.blocked_reason = Some("finder member: unavailableBackend".into());
    assert_eq!(status.detail(), format!("{plain}; blocked reason: finder member: unavailableBackend"));
}
