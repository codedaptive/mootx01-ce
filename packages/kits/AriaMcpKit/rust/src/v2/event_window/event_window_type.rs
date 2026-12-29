/// Both bounds are inclusive epoch-millisecond instants; either may be open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventWindow {
    pub start_millis: Option<i64>,
    pub end_millis: Option<i64>,
}
