// temporal_compression/window_level.rs
//
// `WindowLevel`.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WindowLevel {
    Hour    = 0,
    Day     = 1,
    Week    = 2,
    Month   = 3,
    Quarter = 4,
    Year    = 5,
}
