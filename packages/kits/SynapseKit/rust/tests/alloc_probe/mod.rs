//! Per-thread allocation probe for the tests in this program.
//!
//! The probe is the program's global allocator. It forwards every request to
//! the system allocator and, only on a thread that is inside [`measure`],
//! counts allocations and tracks the live-byte high-water mark. A thread that
//! is not measuring pays one thread-local flag read per allocation, so the
//! other tests in the program run unchanged and cannot disturb a measurement:
//! tests run on parallel threads, and a count that included their allocations
//! would be noise.
//!
//! The counters are plain `Cell`s in `const`-initialised thread-locals. A
//! `const` thread-local with no destructor needs no lazy registration, so
//! reading it from inside the allocator never allocates (a lazily initialised
//! thread-local would recurse into the allocator it is called from).

mod probe_accuracy;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct ProbeAllocator;

#[global_allocator]
static GLOBAL: ProbeAllocator = ProbeAllocator;

thread_local! {
    /// True while this thread is inside `measure`.
    static ARMED: Cell<bool> = const { Cell::new(false) };
    /// Allocation requests (alloc, alloc_zeroed and every realloc) made while armed.
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
    /// Bytes allocated minus bytes freed since `measure` began. Signed: the
    /// closure may free memory that was allocated before it started.
    static LIVE_BYTES: Cell<isize> = const { Cell::new(0) };
    /// Highest `LIVE_BYTES` seen since `measure` began.
    static PEAK_BYTES: Cell<isize> = const { Cell::new(0) };
}

/// Record `delta` live bytes (and one allocation request when `counts`) on
/// the calling thread, if it is armed. `try_with` because the allocator also
/// runs while a thread's locals are being torn down, when they are gone.
fn note(delta: isize, counts: bool) {
    let _ = ARMED.try_with(|armed| {
        if !armed.get() {
            return;
        }
        if counts {
            let _ = ALLOCATIONS.try_with(|c| c.set(c.get() + 1));
        }
        let _ = LIVE_BYTES.try_with(|live| {
            let now = live.get() + delta;
            live.set(now);
            let _ = PEAK_BYTES.try_with(|peak| {
                if now > peak.get() {
                    peak.set(now);
                }
            });
        });
    });
}

unsafe impl GlobalAlloc for ProbeAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            note(layout.size() as isize, true);
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            note(layout.size() as isize, true);
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        note(-(layout.size() as isize), false);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            note(new_size as isize - layout.size() as isize, true);
        }
        p
    }
}

/// What one `measure` call saw on its own thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Measurement {
    /// Allocation requests (a `realloc` counts as one).
    pub allocations: usize,
    /// High-water mark of live heap bytes above the level at entry.
    pub peak_live_bytes: usize,
}

/// Run `f` and report the allocations it made on this thread.
///
/// Work `f` hands to other threads is not counted; the scans measured here
/// run on the calling thread. Calls do not nest.
pub fn measure<R>(f: impl FnOnce() -> R) -> (R, Measurement) {
    ALLOCATIONS.with(|c| c.set(0));
    LIVE_BYTES.with(|c| c.set(0));
    PEAK_BYTES.with(|c| c.set(0));
    ARMED.with(|a| a.set(true));
    let result = f();
    ARMED.with(|a| a.set(false));
    let measurement = Measurement {
        allocations: ALLOCATIONS.with(|c| c.get()),
        peak_live_bytes: PEAK_BYTES.with(|c| c.get()).max(0) as usize,
    };
    (result, measurement)
}
