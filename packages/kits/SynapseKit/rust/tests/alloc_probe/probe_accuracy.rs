// codechi:test zut
//! The probe's own checks: it counts the blocks it is asked about, and only on
//! the measuring thread.

use super::*;

/// The probe has to see allocations at all, or every bound that reads it
/// would pass on a probe that counts nothing. The vector is sized before the
/// measurement, so the closure's allocations are exactly its 1000 boxes.
///
/// The Swift twin is `allocationProbeCountsTheBlocksItIsAskedAbout` in
/// FloatTableScanTests.swift (R-14).
#[test]
fn allocation_probe_counts_the_blocks_it_is_asked_about() {
    let kept: Vec<Box<[u8; 256]>> = Vec::with_capacity(1000);
    let (kept, reading) = measure(move || {
        let mut kept = kept;
        for i in 0..1000usize {
            kept.push(std::hint::black_box(Box::new([i as u8; 256])));
        }
        kept
    });
    assert_eq!(kept.len(), 1000);
    assert_eq!(reading.allocations, 1000, "1000 boxes made {} allocations", reading.allocations);
    assert!(
        reading.peak_live_bytes >= 1000 * 256,
        "{} live bytes for 1000 boxes of 256 bytes",
        reading.peak_live_bytes
    );
}

/// A measurement counts the measuring thread's allocations and no other
/// thread's: tests run in parallel, and a count that took in their work would
/// be noise.
///
/// The Swift twin is `allocationProbeCountsOnlyTheCallingThreadWhenAskedTo`
/// in FloatTableScanTests.swift (R-14).
#[test]
fn allocation_probe_counts_only_the_calling_thread_when_asked_to() {
    let ((), reading) = measure(|| {
        std::thread::spawn(|| {
            let mut keep: Vec<Vec<u8>> = Vec::new();
            for i in 0..5000usize {
                keep.push(vec![i as u8; 64]);
            }
            std::hint::black_box(keep.len());
        })
        .join()
        .expect("allocating thread");
    });
    // Spawning and joining a thread allocates a handful of blocks on this
    // thread; the 5000 arrays belong to the other one.
    assert!(
        reading.allocations < 500,
        "{} allocations counted for work done on another thread",
        reading.allocations
    );
}
