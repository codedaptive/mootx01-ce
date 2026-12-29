//! `MAX_REQUEST_BYTES`: the control channel's request-line cap.

/// Read cap (64 KiB) to guard against an unbounded request line.
pub(super) const MAX_REQUEST_BYTES: usize = 64 * 1024;
