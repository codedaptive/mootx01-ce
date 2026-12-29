#[cfg(any(test, feature = "test-seams"))]
use std::cell::Cell;

#[cfg(any(test, feature = "test-seams"))]
thread_local! {
    static PAGE_SIZE: Cell<Option<usize>> = const { Cell::new(None) };
}

#[cfg(any(test, feature = "test-seams"))]
pub fn set_facts_backfill_page_size_for_testing(size: Option<usize>) {
    PAGE_SIZE.with(|slot| slot.set(size));
}

pub(crate) fn facts_backfill_page_size() -> usize {
    #[cfg(any(test, feature = "test-seams"))]
    if let Some(size) = PAGE_SIZE.with(Cell::get) {
        return size;
    }
    2_000
}
