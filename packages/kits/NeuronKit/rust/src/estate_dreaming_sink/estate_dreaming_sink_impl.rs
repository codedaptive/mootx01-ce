// estate_dreaming_sink/estate_dreaming_sink_impl.rs
//
// Inherent impl of `EstateDreamingSink`.

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

use super::EstateDreamingSink;

impl<'a> EstateDreamingSink<'a> {
    /// Construct a sink over `coordinator` and `handle` with timestamps at `now`.
    ///
    /// `now` is explicit for determinism: proposal and diary rows use epoch
    /// milliseconds, and successful `propose` calls emit Think events using the
    /// stored proposal id and `now as f64 / 1000.0` epoch seconds.
    pub fn new(coordinator: &'a EstateCoordinator, handle: EstateHandle, now: i64) -> Self {
        Self {
            coordinator,
            handle,
            now,
            write_errors: Vec::new(),
        }
    }
}
