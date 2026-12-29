/// How long Jev rests after a failure that names the service or the path to
/// it (offline, timeout, rate limited, a transport failure): 60 s. In that
/// time every candidate goes to the local judge without a request, so a dead
/// or throttling endpoint costs one timeout a minute rather than one per fact
/// An answer the service gave (a status, a redirect, a malformed
/// or oversized body) does not pause it. Swift twin: `JevFactJudge.pauseSeconds`.
pub const JEV_PAUSE_MILLIS: i64 = 60_000;
