// codechi:test zut
use queuekit::{sortable_hlc, MAX_CLAIM_IDENTIFIER_UTF8_BYTES, MAX_STREAM_ID_UTF8_BYTES};

#[allow(dead_code)]
#[path = "identifier_length_support.rs"]
mod support;
use support::WIDEST_HLC;

#[test]
fn bound_is_the_claim_name_budget() {
    assert_eq!(MAX_CLAIM_IDENTIFIER_UTF8_BYTES, 177);
    assert_eq!(MAX_STREAM_ID_UTF8_BYTES, 176);
    let hlc_len = sortable_hlc(&WIDEST_HLC).len();
    assert_eq!(hlc_len, 43);
    assert_eq!(33 + hlc_len + 2 + MAX_CLAIM_IDENTIFIER_UTF8_BYTES, 255);
    let lease_temp = 1 + MAX_STREAM_ID_UTF8_BYTES + ".drain.lease.tmp.".len() + "pid-".len() + 10 + 1 + 36;
    assert_eq!(lease_temp, 245);
    assert!(lease_temp <= 255);
}
