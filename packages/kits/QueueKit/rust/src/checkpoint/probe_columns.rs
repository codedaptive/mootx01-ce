// PROBE_COLUMNS: the columns has_checkpoint projects.

/// The columns `has_checkpoint` reads: the fence ([`is_checkpoint`](fn@super::is_checkpoint)) needs the
/// stream and the status, and the answer needs nothing else.
pub(super) const PROBE_COLUMNS: &[&str] = &["stream_id", "status"];
