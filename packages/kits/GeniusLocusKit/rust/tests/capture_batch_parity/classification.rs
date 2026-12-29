// codechi:test rit
use genius_locus_kit::WriteMode;
use locus_kit::drawer_operational::ContentKind;
use locus_kit::estate_types::LatticeAnchor;

use super::support::{frame, open_one, NOW};

/// Batch capture classifies sentinel UDC frames before storage so federation
/// latticeSubtree scopes evaluate against the real category.
#[test]
fn capture_batch_classifies_sentinel_anchors_before_storage() {
    let (mut coord, handle) = open_one();
    let drawers = coord
        .capture_batch(
            &handle,
            vec![frame("software engineering algorithms data structures")],
            NOW,
        )
        .expect("capture_batch");

    assert_eq!(drawers.len(), 1);
    assert_eq!(
        drawers[0].udc_code, "004",
        "classifiable batch content must not remain under the unclassified sentinel"
    );
}

#[test]
fn code_kind_reaches_fdc_005_through_single_and_batch_capture() {
    let (mut coord, handle) = open_one();

    let mut short_code = frame("x += 1");
    short_code.kind = ContentKind::Code;
    short_code.lattice_anchor = LatticeAnchor::new(
        "000", Some("004".to_string()), None, Some("Q1".to_string()));
    let single = coord.capture_with_mode(
        &handle, short_code, NOW, WriteMode::Regular).expect("single capture");
    assert_eq!(single.udc_code, "005");
    assert_eq!(single.wikidata_qid, None);
    assert_eq!(single.udc_facets.as_deref(), Some("004"));
    assert_eq!(single.wikidata_qids_secondary.as_deref(), Some("Q1"));

    let mut swift_code = frame(
        "import Foundation\npublic struct User { public let name: String }");
    swift_code.kind = ContentKind::Code;
    let batch = coord.capture_batch(&handle, vec![swift_code], NOW).expect("batch capture");
    assert_eq!(batch[0].udc_code, "005");
    assert_eq!(batch[0].wikidata_qid.as_deref(), Some("Q17118377"));
}

// -----------------------------------------------------------------------
// encode-perf #31 Phase 1 — parallel classify parity
// -----------------------------------------------------------------------

/// Parallel classify parity (encode-perf #31): `capture_batch` (parallel
/// classify) and `capture_with_mode` (single-frame serial classify) must
/// produce the same lattice anchor for identical content, and the batch
/// result must preserve the original frame order.
///
/// The FDC encoder is deterministic over the immutable pinned codebook, so
/// the serial fast-path (len ≤ cap) and the thread::scope chunked path
/// (len > cap) must agree on every code. The 20 fixed frames below are
/// large enough to exercise the parallel path on most machines where
/// `available_parallelism() < 20`. Order preservation is the load-bearing
/// contract of the index-based result reassembly in the chunked path.
///
/// Mirrors Swift `CaptureBatchTests.captureBatchClassifyParityWithSingleFrameCapture`.
// slow: the shared 20-content fixture compares every batch anchor with single-frame classification and crosses capture_batch's available_parallelism() cut on hosts with fewer than 20 workers.
#[test]
fn capture_batch_parallel_classify_parity_with_single_frame() {
    use locus_kit::frames::CaptureFrame;
    use genius_locus_kit::WriteMode;

    // 20 frames with distinctly classifiable CS content — same set as the
    // Swift parity test so cross-port comparison is trivial.
    let contents: &[&str] = &[
        "software engineering algorithms data structures programming",
        "compiler design lexical analysis parsing grammars",
        "database systems relational algebra SQL transactions",
        "operating systems process scheduling memory management",
        "computer networks TCP IP protocols routing",
        "machine learning neural networks gradient descent",
        "object-oriented programming design patterns inheritance",
        "cryptography encryption public key infrastructure",
        "distributed systems consensus fault tolerance",
        "software testing unit tests integration coverage",
        "algorithms complexity sorting searching trees",
        "computer architecture CPU cache pipeline",
        "functional programming lambda calculus type systems",
        "version control git branching merging workflows",
        "cloud computing containers microservices deployment",
        "web development HTTP REST API JSON",
        "mobile application iOS Android platform SDK",
        "code review refactoring technical debt maintainability",
        "concurrency threads parallelism synchronization locks",
        "data science analytics statistics programming Python",
    ];

    // Estate 1: capture_batch path (parallel classify for len > cap).
    let (mut batch_coord, batch_handle) = open_one();
    let batch_frames: Vec<CaptureFrame> = contents.iter().map(|c| frame(c)).collect();
    let batch_drawers = batch_coord
        .capture_batch(&batch_handle, batch_frames, NOW)
        .expect("capture_batch must succeed");
    assert_eq!(
        batch_drawers.len(),
        contents.len(),
        "capture_batch must return one drawer per input frame"
    );

    // Estate 2: capture_with_mode path (single-frame serial classify).
    let (mut serial_coord, serial_handle) = open_one();
    let mut classified_count = 0usize;
    for (i, content) in contents.iter().enumerate() {
        let serial_drawer = serial_coord
            .capture_with_mode(&serial_handle, frame(content), NOW, WriteMode::Regular)
            .expect("capture_with_mode must succeed");

        // Batch code must equal the single-frame code for the same content.
        // Holds for BOTH classified codes and the "000" sentinel (UNRESOLVED):
        // the FDC encoder is deterministic, so the same text always produces
        // the same result regardless of which path (serial vs parallel) runs it.
        assert_eq!(
            batch_drawers[i].udc_code, serial_drawer.udc_code,
            "batch result[{i}] code '{}' must equal single-frame code '{}' for '{content}'",
            batch_drawers[i].udc_code, serial_drawer.udc_code,
        );
        if batch_drawers[i].udc_code != "000" {
            classified_count += 1;
        }
    }
    // At least some content must be classified (confirms the classify logic
    // actually ran and is not silently no-oping on every frame).
    assert!(
        classified_count > 0,
        "at least one frame must be classified to a non-sentinel code; got 0 of {}",
        contents.len()
    );
}
