use std::sync::Arc;

const FIXED_NOW_MS: i64 = 1_700_000_000_000;

pub fn fixed_clock() -> Arc<dyn Fn() -> i64 + Send + Sync> {
    Arc::new(|| FIXED_NOW_MS)
}
