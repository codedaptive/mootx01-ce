use std::sync::atomic::Ordering;

use super::{GLOBAL_4XX_COUNTER, GLOBAL_5XX_COUNTER, GLOBAL_RPC_COUNTER};

pub(crate) fn record_response_counters(status: u16) {
    match status {
        400..=499 => {
            GLOBAL_4XX_COUNTER.fetch_add(1, Ordering::Relaxed);
        }
        500..=599 => {
            GLOBAL_5XX_COUNTER.fetch_add(1, Ordering::Relaxed);
        }
        _ => {}
    }
    if status != 202 {
        GLOBAL_RPC_COUNTER.fetch_add(1, Ordering::Relaxed);
    }
}
