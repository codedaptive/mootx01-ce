// codechi:test zut
use super::manager_lane_reply_cap::ManagerLaneReplyCap;

#[test]
fn limit_is_16_kib() {
    assert_eq!(ManagerLaneReplyCap::LIMIT, 16_384);
}
