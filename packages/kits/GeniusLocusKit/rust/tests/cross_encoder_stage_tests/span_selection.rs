// codechi:test rit
// Span selection: the windowed fallback, span rows, strict spans, and the
// transcript eligibility the strict pool applies.

use genius_locus_kit::cross_encoder_stage::{self as stage, reason};
use genius_locus_kit::span_rerank::{SpanRerankVector, StrictSpanRerankVector};

use super::open_estate;
use super::support::{request, NOW, QUERY};

// ── span selection ──────────────────────────────────────────────────────────

#[test]
fn windowed_fallback_yields_bounded_spans() {
    let content: Vec<String> = (0..130).map(|i| format!("w{i}")).collect();
    let content = content.join(" ");
    let spans = stage::select_spans(&content, None, None, 3, 60, 2);
    assert_eq!(spans.len(), 3);
    assert!(spans.iter().all(|s| !s.is_empty() && s.split(' ').count() <= 60));
    assert!(spans[0].starts_with("w0 w1 "));
    assert!(spans[2].starts_with("w60 ") && spans[2].ends_with(" w119"));
    assert!(stage::select_spans("   ", None, None, 3, 60, 2).is_empty());
    assert!(stage::select_spans(&content, None, None, 0, 60, 2).is_empty());
}

#[test]
fn span_rows_are_ranked_by_cosine_and_rebuilt_from_bounds() {
    let content: Vec<String> = (0..20).map(|i| format!("w{i}")).collect();
    let content = content.join(" ");
    let rows = vec![
        SpanRerankVector { index: 0, int8: vec![10, 0], scale: 0.01, start_word: 0, end_word: 5, content_version: String::new() },
        SpanRerankVector { index: 1, int8: vec![100, 0], scale: 0.01, start_word: 5, end_word: 10, content_version: String::new() },
        SpanRerankVector { index: 2, int8: vec![50, 0], scale: 0.01, start_word: 10, end_word: 40, content_version: String::new() },
    ];
    let spans = stage::select_spans(&content, Some(&rows), Some(&[1.0, 0.0]), 2, 60, 2);
    assert_eq!(spans, vec!["w5 w6 w7 w8 w9".to_string(), "w10 w11 w12 w13 w14 w15 w16 w17 w18 w19".to_string()]);
    let wrong = vec![SpanRerankVector { index: 0, int8: vec![1, 2, 3], scale: 1.0, start_word: 0, end_word: 5, content_version: String::new() }];
    let fallback = stage::select_spans(&content, Some(&wrong), Some(&[1.0, 0.0]), 2, 60, 2);
    assert_eq!(fallback, vec![content.clone()]);
}

#[test]
fn strict_span_selection_requires_fresh_rows_and_never_windows() {
    let content = "zero one two three four five";
    let fresh = vec![StrictSpanRerankVector {
        vector: SpanRerankVector { index: 0, int8: vec![127, 0], scale: 0.01, start_word: 0, end_word: 3, content_version: String::new() },
        content_version: genius_locus_kit::span_content_version::span_content_version(content),
    }];
    assert_eq!(
        stage::select_strict_spans(content, &fresh, &[1.0, 0.0], 3, &genius_locus_kit::span_content_version::span_content_version(content)).unwrap(),
        vec!["zero one two".to_string()]
    );
    let mut stale = fresh.clone();
    stale[0].content_version = "0000000000000000".to_string();
    assert_eq!(stage::select_strict_spans(content, &stale, &[1.0, 0.0], 3, &genius_locus_kit::span_content_version::span_content_version(content)), Err(reason::STRICT_SPANS_STALE));
    assert_eq!(stage::select_strict_spans(content, &[], &[1.0, 0.0], 3, &genius_locus_kit::span_content_version::span_content_version(content)), Err(reason::STRICT_SPANS_UNAVAILABLE));
}

#[test]
fn transcript_eligibility_accepts_declared_and_multiline_legacy_turns() {
    use locus_kit::drawer::Drawer;
    use locus_kit::drawer_operational::ContentKind;

    let legacy = Drawer::new("legacy", "\nUser:\nThe LME summary is attached.\nIt includes the evidence receipt.\n\nAssistant: I will preserve the receipt\nand keep the original query bytes.", "room", "test", NOW, "test");
    assert_eq!(stage::classify_transcript(&legacy), stage::TranscriptEligibility::LegacyRoleTurns);
    let prose = Drawer::new("prose", "The report begins with an editorial note.\nUser: where is the file?\nAssistant: it is in the cabinet", "room", "test", NOW, "test");
    assert_eq!(stage::classify_transcript(&prose), stage::TranscriptEligibility::NotTranscript);
    let quoted = Drawer::new("quoted", "> User: where is the file?\n> Assistant: it is in the cabinet", "room", "test", NOW, "test");
    assert_eq!(stage::classify_transcript(&quoted), stage::TranscriptEligibility::NotTranscript);
    let mut declared = Drawer::new("declared", "ordinary prose remains authoritative when declared transcript", "room", "test", NOW, "test");
    declared.operational_bitmap = ContentKind::Transcript.raw_value() << 6;
    assert_eq!(stage::classify_transcript(&declared), stage::TranscriptEligibility::DeclaredTranscript);
}

#[test]
// slow: recall uses the shared 200-row golden-input estate before testing strict transcript eligibility and order.
fn strict_transcript_pool_retains_eligible_hits_in_order() {
    let (coord, h) = open_estate();
    let result = coord.recall_scored(&h, request(3, Some(QUERY), None, None), NOW + 1000).unwrap();
    let mut eligible = result.hits[0].clone();
    eligible.drawer.as_mut().unwrap().operational_bitmap = 2 << 6;
    let prose = result.hits[1].clone();
    let mut quoted = result.hits[2].clone();
    quoted.drawer.as_mut().unwrap().content = "> User: where is the file?\n> Assistant: it is in the cabinet".to_string();
    let filtered = stage::strict_transcript_pool(&[eligible.clone(), prose, quoted]);
    assert_eq!(filtered.iter().map(|hit| &hit.id).collect::<Vec<_>>(), vec![&eligible.id]);
}

#[test]
// slow: strict provenance exclusions are applied to recalled hits from the shared 200-row golden-input estate.
fn strict_transcript_pool_excludes_sensitive_and_unknown_capture_provenance() {
    let (coord, h) = open_estate();
    let result = coord.recall_scored(&h, request(1, Some(QUERY), None, None), NOW + 1000).unwrap();
    for raw in [0_i64, 16, 32, 48, 63] {
        let mut hit = result.hits[0].clone();
        let drawer = hit.drawer.as_mut().unwrap();
        drawer.operational_bitmap = 2 << 6; // Declared transcript, regardless of wording.
        drawer.provenance = raw << 30;
        let selected = stage::strict_transcript_pool(&[hit.clone()]);
        if raw == 0 || raw == 16 {
            assert_eq!(selected.len(), 1);
            assert_eq!(selected[0].id, hit.id);
        } else {
            assert!(selected.is_empty(), "capture sensitivity {raw} reached strict pool");
        }
    }
}
