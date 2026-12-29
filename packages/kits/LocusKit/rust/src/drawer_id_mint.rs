// drawer_id_mint.rs — where a captured drawer's id comes from.
//
// Every drawer row the estate mints (single capture, batch capture, dataset
// handle) takes its id from `mint_drawer_id`: a fresh v4 UUID in its
// lowercase hyphenated spelling.
//
// Under `test-seams` (or a test build) a thread can opt into a sequence
// instead (`set_sequential_drawer_ids`): ids
// `00000000-0000-4000-8000-<12 hex digits>` counting up from 1, in mint
// order, on that thread only. A fixture built twice then carries the same
// ids, so a recorded recall output whose ties fall to the id comparison is
// reproducible across runs (GeniusLocusKit `recall_golden_capture`). The
// sequence is per thread so parallel tests never share it. Compiled out of
// a normal build: zero production footprint.

#[cfg(any(test, feature = "test-seams"))]
thread_local! {
    static SEQUENCE: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// The id of the next drawer row this thread mints.
pub(crate) fn mint_drawer_id() -> String {
    #[cfg(any(test, feature = "test-seams"))]
    if let Some(next) = SEQUENCE.with(|s| s.get()) {
        SEQUENCE.with(|s| s.set(Some(next + 1)));
        return format!("00000000-0000-4000-8000-{next:012x}");
    }
    uuid::Uuid::new_v4().to_string()
}

/// TEST-ONLY: `true` makes this thread mint sequential drawer ids starting
/// again at 1; `false` returns it to fresh v4 UUIDs.
#[cfg(any(test, feature = "test-seams"))]
pub fn set_sequential_drawer_ids(on: bool) {
    SEQUENCE.with(|s| s.set(on.then_some(1)));
}
