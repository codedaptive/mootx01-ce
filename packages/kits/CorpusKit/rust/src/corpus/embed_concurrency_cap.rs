// embed_concurrency_cap.rs: `Corpus::embed_concurrency_cap`, the embed fan-out cap for the current encode speed.

use super::*;

impl Corpus {
    /// Max concurrent embed operations for the current `encode_speed`. Foreground
    /// uses all logical cores; background uses `cores / 4` (floor 1) so a large
    /// background import leaves about 75% of the machine free. Cores come from
    /// `available_parallelism`, which is uniform across Windows and Linux. The
    /// `/ 4` divisor is the one tuning knob.
    pub(super) fn embed_concurrency_cap(&self) -> usize {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        let speed = self
            .encode_speed
            .lock()
            .map(|g| *g)
            .unwrap_or(EncodeSpeed::Foreground);
        match speed {
            EncodeSpeed::Foreground => cores.max(1),
            EncodeSpeed::Background => (cores / 4).max(1),
        }
    }
}
