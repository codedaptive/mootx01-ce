//! Validation: heap allocations per folded change stay flat as a wing's stored
//! state grows (GROUP=validation). The counting allocator below is this
//! program's global allocator; it is declared here and in no other program, so
//! no other test runs under it. It needs unsafe delegation to the system
//! allocator to count calls.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::io::Write;
use std::sync::Arc;

use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;
use persistence_kit::Storage;

#[path = "../support/wing_lexicon_fold.rs"]
mod support;
use support::{change, checkpoint, counts, doc, fold, prepared};

thread_local! {
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
}

struct CountingAllocator;

#[global_allocator]
static ALLOC: CountingAllocator = CountingAllocator;

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|count| count.set(count.get().wrapping_add(1)));
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCS.try_with(|count| count.set(count.get().wrapping_add(1)));
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCS.try_with(|count| count.set(count.get().wrapping_add(1)));
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

fn allocation_fixture(extra_documents: usize) -> (Arc<dyn Storage>, WingLexiconStore) {
    let (storage, store) = prepared();
    let mut seed: Vec<_> = (0..8).map(|i| {
        change(None, &doc(&format!("revision-{i}"), 1, "oldterm sharedterm oldcontext"))
    }).collect();
    seed.extend((0..extra_documents).map(|i| {
        change(None, &doc(&format!("seed-{i}"), 1,
            &format!("seedalpha{i} seedbeta{i} seedgamma{i}")))
    }));
    fold(&storage, &store, &seed);
    (storage, store)
}

#[test]
fn fold_allocations_per_change_stay_flat_as_stored_state_grows() {
    const K: usize = 8;
    // The two marginals differ by a few hundred allocations from run to run;
    // one whole-state copy per change adds about 21,000 to the large marginal.
    const SLACK: u64 = 2_000;
    let changes: Vec<_> = (0..8).flat_map(|i| {
        let id = format!("revision-{i}");
        let old = doc(&id, 1, "oldterm sharedterm oldcontext");
        let new = doc(&id, 2, "newterm sharedterm newcontext");
        let fresh = doc(&format!("fresh-{i}"), 1, "freshterm freshcontext sharedterm");
        [change(Some(&old), &new), change(None, &fresh)]
    }).collect();

    let measure = |extra_documents, batch_len| {
        let (storage, store) = allocation_fixture(extra_documents);
        let vocab = counts(&storage).vocab_size;
        if extra_documents == 1 { assert!(vocab < 20); } else { assert!(vocab >= 500); }
        let before = ALLOCS.with(Cell::get);
        fold(&storage, &store, &changes[..batch_len]);
        let allocations = ALLOCS.with(Cell::get) - before;
        assert_eq!(checkpoint(&storage).reason.as_deref(), Some("sourceMutation"));
        allocations
    };
    let small_marginal = measure(1, 2 * K) - measure(1, K);
    let large_marginal = measure(210, 2 * K) - measure(210, K);
    writeln!(std::io::stderr().lock(),
        "fold allocations: small={small_marginal}, large={large_marginal}, slack={SLACK}").unwrap();
    assert!(small_marginal > 0);
    // A whole-state copy per change adds allocations on the order of stored entries per change.
    assert!(large_marginal <= small_marginal + SLACK,
        "large marginal {large_marginal} exceeds small {small_marginal} plus {SLACK}");
}
