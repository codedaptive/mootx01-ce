// codechi:test zut
use super::*;

// ── Empty / single-sentence ──────────────────────────────────────

#[test]
fn empty_input_returns_empty() {
    assert!(sentences("").is_empty());
}

#[test]
fn single_sentence_no_terminator_returns_full_input() {
    let text = "this is one fragment with no terminator";
    let segs = sentences(text);
    assert_eq!(segs.len(), 1);
    assert_eq!(segs[0], text);
}

// ── Delimiter reference ──────────────────────────────────────────

#[test]
fn delimiter_splits_on_period_exclaim_question() {
    let text = "First. Second! Third? Fourth";
    let segs = sentences(text);
    assert_eq!(segs.len(), 4);
    assert_eq!(segs[0], "First.");
    assert_eq!(segs[1], " Second!");
    assert_eq!(segs[2], " Third?");
    assert_eq!(segs[3], " Fourth");
}

/// Newline is kept at the end of each split segment. The last segment
/// has no trailing newline.
#[test]
fn delimiter_splits_on_newline() {
    let text = "Line one\nLine two\nLine three";
    let segs = sentences(text);
    assert_eq!(segs.len(), 3);
    assert!(segs[0].ends_with('\n'));
    assert!(segs[1].ends_with('\n'));
    assert!(!segs[2].ends_with('\n'));
}

/// Segments concatenate back to the original input exactly.
#[test]
fn delimiter_total_coverage() {
    let text = "Alpha. Beta! Gamma? Delta\nEpsilon";
    let segs = sentences(text);
    let rejoined: String = segs.join("");
    assert_eq!(rejoined, text);
}

// ── Pathological inputs ──────────────────────────────────────────

#[test]
fn input_with_only_terminators_produces_empty_but_covering_segments() {
    let text = "...";
    let segs = sentences(text);
    assert_eq!(segs.len(), 3);
    for s in &segs {
        assert_eq!(s.as_str(), ".");
    }
    let rejoined: String = segs.join("");
    assert_eq!(rejoined, text);
}

#[test]
fn input_without_terminator_yields_single_segment() {
    let text = "no terminators here";
    let segs = sentences(text);
    assert_eq!(segs.len(), 1);
    assert_eq!(segs[0], text);
}

// ── Round trip ───────────────────────────────────────────────────

/// Three plain sentences split into three segments that join back to
/// the input.
#[test]
fn unambiguous_input_splits_into_three_covering_segments() {
    let text = "One sentence. Two sentences. Three sentences.";
    let segs = sentences(text);
    assert_eq!(segs.len(), 3);
    let rejoined: String = segs.join("");
    assert_eq!(rejoined, text);
}

/// Repeated sentences join back to the input exactly.
#[test]
fn repeated_sentences_join_back_to_input() {
    let text = "Round trip. Round trip. Round trip.";
    let segs = sentences(text);
    let rejoined: String = segs.join("");
    assert_eq!(rejoined, text);
}

// ── Distillation eligibility ─────────────────────────────────────

/// Probe text that must segment into at least `MIN_INTRA_ITEM_UNITS`
/// (3, in GeniusLocusKit's fingerprint lane) to be eligible for
/// intra-item distillation.
#[test]
fn probe_text_yields_at_least_three_segments_for_distillation_eligibility() {
    let probe = "Head to head parity probe: the same content filed on both \
the Swift and Rust servers to diff capture, recall, distillation, and lens \
output byte for byte. Distillation needs several sentences. This memory has \
enough sentences to distill. The ports should agree.";
    let segs = sentences(probe);
    let rejoined: String = segs.join("");
    assert_eq!(rejoined, probe, "total-coverage invariant must hold on probe text");
    assert!(
        segs.len() >= 3,
        "probe text must segment into ≥3 units for distillation eligibility \
         (got {})",
        segs.len()
    );
}

// ── UTF-8 multibyte correctness ──────────────────────────────────

/// Verifies that multibyte codepoints are never split and total coverage holds.
#[test]
fn multibyte_input_total_coverage_and_no_panic() {
    let text = "Héllo wörld. Ünïcödé! 日本語？Emoji 😀";
    let segs = sentences(text);
    // Must not panic; all codepoints must survive intact.
    let rejoined: String = segs.join("");
    assert_eq!(rejoined, text, "UTF-8 total coverage invariant");
    // At least the ASCII terminators split the input.
    assert!(segs.len() >= 2);
}
