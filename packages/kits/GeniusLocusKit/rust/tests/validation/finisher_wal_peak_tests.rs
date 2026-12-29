//! Validation: the `mootx01 drain` finisher's heavy duties keep every write-ahead log of the
//! estate within a bounded size.
//!
//! Measure: the peak size in bytes of every estate `.sqlite` file's `-wal` log, sampled every
//! 2 ms while the finisher's heavy stages run (a full container-centroid rebuild, the chest
//! re-bin, the anomaly sweep and the basis retrain) with the duty checkpoint bound at
//! `BOUND_PAGES`, 1,000 pages (4 MB). The estate has 6,000 drawers so that its estate log
//! passes the 1,000-page bound, which the test asserts; the smallest size that does is not
//! measured.
//!
//! Threshold: every peak at most `LIMIT_BYTES`, 32 MiB, and the estate log's peak past the
//! bound, so the bound was exercised. Sources: `LIMIT_BYTES` is the bound plus one re-embed
//! slice (`corpus_kit::content_engine::WRITE_TRANSACTION_RECORDS` records), the largest
//! transaction of the run. The finisher
//! contract is docs/reference/GENIUSLOCUSKIT_SPEC.md:7888-7902 (the `mootx01 drain` bullet:
//! every write-ahead log is checkpointed into its database); the SPEC states no peak threshold.
//!
//! Twin of Swift `FinisherWALPeakTests` (Tests/Validation/GeniusLocusKitValidationTests).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::finisher_estate::FinisherEstate;

/// The duty checkpoint bound under test: 1,000 pages, SQLite's default auto-checkpoint size.
const BOUND_PAGES: i64 = 1_000;
/// The largest size any log may reach: the bound plus one re-embed slice, with room to spare.
const LIMIT_BYTES: u64 = 32 * 1024 * 1024;

/// Every `-wal` file in `dir` with its size in bytes.
fn wal_sizes(dir: &std::path::Path) -> Vec<(String, u64)> {
    std::fs::read_dir(dir).map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.to_string_lossy().ends_with("-wal"))
        .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0)))
        .collect()).unwrap_or_default()
}

#[test]
fn finisher_duties_keep_every_wal_within_its_bound() {
    // Six rooms of 1,000 drawers: every room is past the chest capacity (500), so the re-bin
    // has work, and the anomaly sweep scores the chests it leaves.
    let mut estate = FinisherEstate::provision(6_000, 6, BOUND_PAGES, false);

    let peaks = Arc::new(Mutex::new(BTreeMap::<String, u64>::new()));
    let stop = Arc::new(AtomicBool::new(false));
    let sampler = {
        let (peaks, stop, dir) = (Arc::clone(&peaks), Arc::clone(&stop), estate.dir.to_path_buf());
        std::thread::spawn(move || while !stop.load(Ordering::Relaxed) {
            for (name, bytes) in wal_sizes(&dir) {
                let mut peaks = peaks.lock().unwrap();
                let peak = peaks.entry(name).or_insert(0);
                *peak = (*peak).max(bytes);
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        })
    };
    // What each stage paid and the TRUNCATE checkpoint's busy values are the integration
    // twin's assertions (finisher_wal_bound_tests); this program measures only the peaks.
    estate.run_finisher();
    stop.store(true, Ordering::Relaxed);
    sampler.join().unwrap();

    let peaks = peaks.lock().unwrap().clone();
    assert!(peaks.get("estate.sqlite-wal").is_some_and(|peak| *peak > (BOUND_PAGES as u64) * 4096),
        "the finisher wrote past the bound, so the bound was exercised: {peaks:?}");
    for (name, peak) in &peaks {
        assert!(*peak <= LIMIT_BYTES, "{name} reached {peak} bytes, past the bound plus one transaction ({LIMIT_BYTES})");
    }
}
