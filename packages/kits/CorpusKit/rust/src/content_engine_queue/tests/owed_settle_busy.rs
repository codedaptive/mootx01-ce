// codechi:test zit
use super::super::ContentPassEnd;
use super::owed_settle_fakes::pause_of;
use super::owed_settle_support::*;
use std::time::Duration;

#[test]
fn busy_owed_settle_pauses_and_skips_the_publish() {
    let mut f = owed_settle_fixture();
    let owed = f.settle_owed_at;
    assert!(f.busy_watermark() < f.progress());
    f.fail_basis_reads("database is locked");
    let mut pauses = Vec::new();
    for _ in 0..2 {
        let end = f.pass();
        pauses.push(pause_of(&end));
        assert!(f.pending_publish, "a busy owed settle skips the publish");
        assert_eq!(f.settle_owed_at, owed, "a busy owed settle stays owed");
        assert_eq!(f.busy_watermark(), f.progress(), "the busy owed settle records the busy-failure watermark");
    }
    assert_eq!(pauses, vec![Some(Duration::from_millis(50)), Some(Duration::from_millis(100))]);

    f.clear_basis_reads();
    let cleared = f.pass();
    assert!(matches!(cleared, ContentPassEnd::Idle));
    assert_eq!(f.settle_owed_at, None);
    assert!(!f.pending_publish);
}

#[test]
fn non_busy_owed_settle_error_clears_and_skips_the_publish() {
    let mut f = owed_settle_fixture();
    let watermark = f.busy_watermark();
    assert!(watermark < f.progress());
    f.busy_backoff = Some(Duration::from_millis(100));
    f.fail_basis_reads("disk I/O error");
    let end = f.pass();
    assert!(matches!(end, ContentPassEnd::Idle));
    assert!(f.pending_publish, "the failed owed settle skips this pass's publish");
    assert_eq!(f.settle_owed_at, None);
    assert_eq!(f.busy_backoff, None);
    assert_eq!(f.busy_watermark(), watermark, "a non-busy error records no busy-failure watermark");
}
