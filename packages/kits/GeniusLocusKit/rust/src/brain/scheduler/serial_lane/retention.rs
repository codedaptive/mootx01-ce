// `RETENTION`: the retention bound for the scheduler's recent-history
// buffers, and the trim that enforces it.

/// Retention bound for `recent_diagnostics`, `recent_outcomes`, and
/// `drain_order_log`. Long-running conformance vectors depend on this exact
/// value to observe the same truncation.
pub const RETENTION: usize = 64;

pub(super) fn trim_retention<T>(buf: &mut Vec<T>) {
    if buf.len() > RETENTION {
        let drop = buf.len() - RETENTION;
        buf.drain(..drop);
    }
}
