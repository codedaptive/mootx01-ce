/// The stop whose child is unreaped past its reap deadline (S-196): the pid the
/// refused start names, and the deadline that expired, in seconds.
#[derive(Clone, Copy, Debug)]
pub(super) struct OverdueStop {
    pub(super) process_id: u32,
    pub(super) waited_seconds: f64,
}
