use std::time::Instant;

pub(super) struct Stall {
    pub(super) start: Instant,
    pub(super) reported: bool,
}
