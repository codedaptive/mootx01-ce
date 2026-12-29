#[derive(Default)]
pub(crate) struct WriteSessions {
    pub(super) open: u64,
    pub(super) finished: u64,
    pub(super) read_point_pending: bool,
    pub(super) read_point_held: bool,
}
