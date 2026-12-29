//! `FixedV2Clock`'s `V2MemoryClock` impl: the clock reads the fixed `now`.

use super::FixedV2Clock;

impl crate::v2::core_memory::V2MemoryClock for FixedV2Clock {
    fn now_millis(&self) -> i64 { self.0 }
}
