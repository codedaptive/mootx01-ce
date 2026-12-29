// temporal_compression/window_level_impl.rs
//
// Inherent impl of `WindowLevel`.

use super::WindowLevel;

impl WindowLevel {
    pub fn next_coarser(self) -> Option<WindowLevel> {
        match self {
            WindowLevel::Hour    => Some(WindowLevel::Day),
            WindowLevel::Day     => Some(WindowLevel::Week),
            WindowLevel::Week    => Some(WindowLevel::Month),
            WindowLevel::Month   => Some(WindowLevel::Quarter),
            WindowLevel::Quarter => Some(WindowLevel::Year),
            WindowLevel::Year    => None,
        }
    }

    pub fn approx_seconds(self) -> i64 {
        match self {
            WindowLevel::Hour    => 3_600,
            WindowLevel::Day     => 86_400,
            WindowLevel::Week    => 604_800,
            WindowLevel::Month   => 2_592_000,
            WindowLevel::Quarter => 7_776_000,
            WindowLevel::Year    => 31_536_000,
        }
    }
}
