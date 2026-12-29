// The encode-drain tests: a burst of regular captures, drained through the real
// Corpus encode worker, all become BM25-recallable, with and without an injected
// transient ingest failure; interleaved captures of two topics are all recalled
// under their own topic. The Rust twins of the burst and sequence tests in Swift
// EncodeDrainNearRealtimeTests.swift.

use std::collections::HashSet;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallEvidencePath, RecallFallbackPolicy,
    RecallOrigin,
};
use genius_locus_kit::WriteMode;
use locus_kit::filter::{Filter, RecallFrame};

use crate::encode_intake_support::{capture_frame, provision_glk_estate, NOW};

// MARK: - BURST (load) — all regular-mode burst captures become recallable

/// A unique, collision-free, high-IDF BM25 token per index. Mirrors the Swift
/// `uniqueToken`: a fixed prefix, the 3-digit index spelled in letters at fixed
/// width (0→'a'…9→'j'), and a consonant suffix so Porter2 does not trim it and
/// no token is a prefix of another.
fn unique_token(i: usize) -> String {
    let padded = format!("{:03}", i);
    let letters: String = padded
        .chars()
        .map(|c| (b'a' + (c as u8 - b'0')) as char)
        .collect();
    format!("qzx{}xq", letters)
}

/// A CorpusKit-BM25-only request isolating the semantic lane the encode worker
/// lights. Mirrors the Swift `corpusOnlyRequest`.
fn corpus_only_request(query: &str) -> GLKRecallRequest {
    GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::CorpusOnly,
        GLKRecallScoring::Raw,
        200,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(query.to_string())
}

/// A burst of regular captures, drained to completion: every one becomes
/// BM25-recallable by its distinctive token, none dropped. Asserts 100% — not a
/// tolerance. Eight captures, the Swift twin's burst: no claim, batch or retry
/// bound on this path is near eight (CONTENT_DRAIN_CLAIM_LIMIT is 2048, CorpusKit
/// rust/src/content_engine_queue/content_drain_claim_limit.rs:15), so a larger burst
/// takes the same path.
///
/// This is the Rust twin of Swift `burstCapturesAllBecomeRecallableNoneDropped`.
/// The Rust InMemory transaction commit mutates live state (snapshot-for-rollback
/// only), so a concurrent bare `send()` insert is never clobbered by the drain's
/// serializable claim — the lost-update that the Swift port had to fix never
/// existed on this port. This test guards that property end-to-end.
#[test]
fn burst_captures_all_become_recallable_none_dropped() {
    let (mut coord, handle) = provision_glk_estate();
    let n = 8usize;
    let mut ids = Vec::with_capacity(n);
    for i in 0..n {
        let d = coord
            .capture_with_mode(
                &handle,
                capture_frame(&unique_token(i)),
                NOW + i as i64,
                WriteMode::Regular,
            )
            .expect("regular capture");
        ids.push(d.id);
    }
    // Wait for the encode to complete. await_encode_drain pumps nothing: it bumps the
    // recall generation, then blocks on the Corpus's background "corpus-content-drain"
    // worker (CorpusKit owns the encode pipeline) to empty the ingest queue, and
    // publishes the vector index once the queue is empty.
    coord.await_encode_drain(&handle).expect("await_encode_drain");

    let mut recalled = 0;
    for i in 0..n {
        let r = coord
            .recall_scored(&handle, corpus_only_request(&unique_token(i)), NOW + 1000)
            .expect("recall_scored");
        if r.hits.iter().any(|h| {
            h.drawer.as_ref().map(|d| d.id.as_str()) == Some(ids[i].as_str())
                && h.sources.contains(&RecallEvidencePath::CorpusBm25)
        }) {
            recalled += 1;
        }
    }
    assert_eq!(
        recalled, n,
        "ALL of the burst must be BM25-recallable end-to-end (got {recalled}/{n})"
    );
}

// MARK: - AT-LEAST-ONCE (transient ingest failure is retried, never lost)

/// A burst where each drawer's first ingest attempt fails transiently: the
/// bounded at-least-once retry re-attempts and lands every job, so every
/// capture is recallable. Nothing is silently dropped on a transient failure.
/// The 3-attempt budget (CONTENT_INGEST_MAX_ATTEMPTS, CorpusKit
/// rust/src/content_engine_queue/content_ingest_max_attempts.rs:7)
/// covers the single retry. Rust twin of Swift
/// `burstWithInjectedTransientIngestFailureStillReaches100Percent`.
#[test]
fn burst_with_injected_transient_ingest_failure_still_reaches_100_percent() {
    let (mut coord, handle) = provision_glk_estate();
    let injected = coord
        .arm_transient_encode_ingest_failures(&handle)
        .expect("the provisioned estate registers a Corpus, so the injector arms");

    let n = 8usize;
    let mut ids = Vec::with_capacity(n);
    for i in 0..n {
        let d = coord
            .capture_with_mode(
                &handle,
                capture_frame(&unique_token(i)),
                NOW + i as i64,
                WriteMode::Regular,
            )
            .expect("regular capture");
        ids.push(d.id);
    }
    coord.await_encode_drain(&handle).expect("await_encode_drain");
    assert_eq!(
        injected.load(std::sync::atomic::Ordering::SeqCst), n,
        "every drawer's first ingest attempt must have hit the injected failure"
    );

    let mut recalled = 0;
    for i in 0..n {
        let r = coord
            .recall_scored(&handle, corpus_only_request(&unique_token(i)), NOW + 1000)
            .expect("recall_scored");
        if r.hits.iter().any(|h| {
            h.drawer.as_ref().map(|d| d.id.as_str()) == Some(ids[i].as_str())
                && h.sources.contains(&RecallEvidencePath::CorpusBm25)
        }) {
            recalled += 1;
        }
    }
    assert_eq!(
        recalled, n,
        "at-least-once retry must land ALL jobs despite injected transient failures (got {recalled}/{n})"
    );
}

// MARK: - SEQUENCE (interleaved / out-of-order)

/// A hybrid request with the Swift twin's limit of 200. `RecallFrame::new`
/// already gives Swift's `.structured` hydration and `.byEventTimeDesc` ordering.
fn hybrid_request_200(query: &str) -> GLKRecallRequest {
    GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Raw,
        200,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text(query.to_string())
}

/// The drawer ids a hybrid recall for `query` returns.
fn recalled_drawer_ids(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    query: &str,
) -> HashSet<String> {
    coord
        .recall_scored(handle, hybrid_request_200(query), NOW + 1000)
        .expect("recall_scored")
        .hits
        .into_iter()
        .filter_map(|h| h.drawer.map(|d| d.id))
        .collect()
}

/// Captures of two topics, interleaved at one instant, are all recalled under
/// their own topic after the drain: the caller needs no ordering. Rust twin of
/// Swift `interleavedCapturesAllRecallableNoOrderingRequirement`.
#[test]
fn interleaved_captures_all_recallable_no_ordering_requirement() {
    let (mut coord, handle) = provision_glk_estate();
    let mut a_ids = Vec::new();
    let mut b_ids = Vec::new();
    for i in 0..4 {
        let (content, ids) = if i % 2 == 0 {
            (format!("alpha topic glacier tundra entry {i}"), &mut a_ids)
        } else {
            (format!("beta topic monsoon savanna entry {i}"), &mut b_ids)
        };
        let d = coord
            .capture_with_mode(&handle, capture_frame(&content), NOW, WriteMode::Regular)
            .expect("regular capture");
        ids.push(d.id);
    }
    coord.await_encode_drain(&handle).expect("await_encode_drain");

    let a_recalled = recalled_drawer_ids(&coord, &handle, "glacier tundra alpha");
    for id in &a_ids {
        assert!(a_recalled.contains(id), "every interleaved topic-A drawer must be recalled");
    }
    let b_recalled = recalled_drawer_ids(&coord, &handle, "monsoon savanna beta");
    for id in &b_ids {
        assert!(b_recalled.contains(id), "every interleaved topic-B drawer must be recalled");
    }
}
