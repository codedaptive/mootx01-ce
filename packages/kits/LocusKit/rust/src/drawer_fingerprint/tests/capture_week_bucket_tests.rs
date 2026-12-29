// codechi:test zut
// capture_week_bucket: pre-epoch zero, post-epoch modulo 256.

use crate::drawer_fingerprint::capture_week_bucket;
use crate::drawer_fingerprint::capture_week_bucket::CAPTURE_WEEK_EPOCH_SECONDS;

#[test]
fn capture_week_bucket_zero_before_2020_epoch() {
    assert_eq!(capture_week_bucket(0), 0);
    assert_eq!(capture_week_bucket(CAPTURE_WEEK_EPOCH_SECONDS), 0);
    assert_eq!(capture_week_bucket(CAPTURE_WEEK_EPOCH_SECONDS - 1), 0);
}

#[test]
fn capture_week_bucket_counts_weeks_from_epoch() {
    // Inputs are epoch MILLISECONDS; ×1000 the seconds arithmetic.
    // Exactly 1 week after epoch -> bucket 1.
    let one_week = (CAPTURE_WEEK_EPOCH_SECONDS + 7 * 86_400) * 1000;
    assert_eq!(capture_week_bucket(one_week), 1);
    // 10 weeks -> bucket 10.
    let ten_weeks = (CAPTURE_WEEK_EPOCH_SECONDS + 10 * 7 * 86_400) * 1000;
    assert_eq!(capture_week_bucket(ten_weeks), 10);
}

#[test]
fn capture_week_bucket_wraps_at_256() {
    // Inputs are epoch MILLISECONDS; ×1000 the seconds arithmetic.
    // 256 weeks after epoch -> bucket 0 (wraps).
    let two_fifty_six_weeks = (CAPTURE_WEEK_EPOCH_SECONDS + 256 * 7 * 86_400) * 1000;
    assert_eq!(capture_week_bucket(two_fifty_six_weeks), 0);
    // 257 weeks -> bucket 1.
    let two_fifty_seven_weeks = (CAPTURE_WEEK_EPOCH_SECONDS + 257 * 7 * 86_400) * 1000;
    assert_eq!(capture_week_bucket(two_fifty_seven_weeks), 1);
}
