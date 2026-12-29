/// DoS bound for the unauthenticated loopback read APIs. The dropbox-ID set
/// derived from the event stream is attacker-influenceable (a poisoned local
/// stats store can mint many unique dropbox IDs), and each ID drives a
/// separate per-dropbox metric query. 200 is far above any real installation
/// while bounding worst-case fan-out.
pub(super) const MAX_DROPBOX_IDS_PER_QUERY: usize = 200;
