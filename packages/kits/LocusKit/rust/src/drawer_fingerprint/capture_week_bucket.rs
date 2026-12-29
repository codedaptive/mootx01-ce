/// Reference epoch for the capture-week bucket: 2020-01-01 00:00 UTC, in epoch seconds.
pub(super) const CAPTURE_WEEK_EPOCH_SECONDS: i64 = 1_577_836_800;

/// The capture-week bucket: whole weeks from the 2020 epoch to the event time, modulo
/// 256. Times before the epoch bucket at zero.
///
/// `event_time` is epoch MILLISECONDS. The bucket arithmetic runs in seconds, so the
/// conversion happens at this boundary and the seconds constants stay unchanged. That
/// keeps the bucket identical across ports for any instant. Receives `drawer.event_time`
/// (two-clock ingest) so bulk historical content buckets to the authorship week, not the
/// ingest instant.
pub fn capture_week_bucket(event_time: i64) -> u8 {
    let seconds = event_time.div_euclid(1000) - CAPTURE_WEEK_EPOCH_SECONDS;
    if seconds <= 0 {
        return 0;
    }
    let weeks = seconds / (7 * 86_400);
    (weeks % 256) as u8
}
