// codechi:test rit
use aria_mcp::result_composer::{
    render_s1_row, render_s2_row, structured_row_object, CandidateRowData,
};
use aria_mcp::v2::recall_lens::{v2_row_span_text, V2_SPAN_TEXT_WORD_CAP};
use genius_locus_kit::span_content_version::span_content_version;
use genius_locus_kit::span_rerank::SpanRerankHit;
use locus_kit::drawer::Drawer;

fn words() -> String {
    (0..70).map(|n| format!("w{n}")).collect::<Vec<_>>().join(" ")
}

fn drawer(content: &str, raw: i64) -> Drawer {
    let mut drawer = Drawer::new("row", content, "room", "test", 0, "test");
    drawer.provenance = raw << 30;
    drawer
}

fn hit(content: &str, start: usize, end: usize) -> SpanRerankHit {
    SpanRerankHit {
        item_id: "row".to_owned(),
        best_span_index: 0,
        best_span_start: start,
        best_span_end: end,
        cosine: 0.5,
        bm25_rank: 1,
        content_version: span_content_version(content),
    }
}

fn row() -> CandidateRowData {
    CandidateRowData::new(
        "id-1",
        Some("Span subject"),
        Some("Body first. Body second."),
        None::<String>,
        "2026-01-01T00:00:00Z",
        Some(0.5),
    )
}

#[test]
fn span_text_caps_at_sixty_words() {
    let content = words();
    let drawer = drawer(&content, 0);
    let hit = hit(&content, 5, 70);
    assert_eq!(V2_SPAN_TEXT_WORD_CAP, 60);
    assert_eq!(
        v2_row_span_text(&drawer, Some(&hit)).as_deref(),
        Some("w5 w6 w7 w8 w9 w10 w11 w12 w13 w14 w15 w16 w17 w18 w19 w20 w21 w22 w23 w24 w25 w26 w27 w28 w29 w30 w31 w32 w33 w34 w35 w36 w37 w38 w39 w40 w41 w42 w43 w44 w45 w46 w47 w48 w49 w50 w51 w52 w53 w54 w55 w56 w57 w58 w59 w60 w61 w62 w63 w64")
    );
}

#[test]
fn span_text_short_span_is_exact() {
    let content = words();
    assert_eq!(
        v2_row_span_text(&drawer(&content, 0), Some(&hit(&content, 2, 4))).as_deref(),
        Some("w2 w3")
    );
}

#[test]
fn span_text_keeps_whole_grapheme_clusters() {
    let content = "un cafe\u{0301} noir";
    assert_eq!(
        v2_row_span_text(&drawer(content, 0), Some(&hit(content, 1, 2))).as_deref(),
        Some("cafe\u{0301}")
    );
}

#[test]
fn span_text_withheld_body_carries_none() {
    let content = words();
    let hit = hit(&content, 0, 3);
    for raw in [32, 48, 63] {
        assert_eq!(v2_row_span_text(&drawer(&content, raw), Some(&hit)), None, "raw {raw}");
    }
    for raw in [0, 16] {
        assert_eq!(
            v2_row_span_text(&drawer(&content, raw), Some(&hit)).as_deref(),
            Some("w0 w1 w2"),
            "raw {raw}"
        );
    }
}

#[test]
fn span_text_stale_version_falls_back() {
    let content = words();
    let mut hit = hit(&content, 0, 3);
    hit.content_version = "0000000000000000".to_owned();
    assert_eq!(v2_row_span_text(&drawer(&content, 0), Some(&hit)), None);
}

#[test]
fn span_text_without_hit_is_none() {
    assert_eq!(v2_row_span_text(&drawer(&words(), 0), None), None);
}

#[test]
fn span_row_renders_whole_normalized_span() {
    let mut row = row();
    row.span_text = Some("First sentence here. Second\nline keeps going well past one hundred and twenty grapheme clusters so the old cap would have cut it short, and it does not stop.".to_owned());
    let expected = "First sentence here. Second line keeps going well past one hundred and twenty grapheme clusters so the old cap would have cut it short, and it does not stop.";
    assert_eq!(render_s1_row(&row).split(" · ").nth(2), Some(expected));
    assert_eq!(render_s2_row(&row).split(" · ").nth(2), Some(expected));
    assert_eq!(structured_row_object(&row)["bestSpan"], expected);
}

#[test]
fn no_span_row_keeps_first_sentence() {
    let mut row = row();
    assert_eq!(row.span_text, None);
    for span in [None, Some(" \n  ".to_owned())] {
        row.span_text = span;
        assert_eq!(render_s1_row(&row).split(" · ").nth(2), Some("Body first."));
        assert_eq!(render_s2_row(&row).split(" · ").nth(2), Some("Body first."));
        assert_eq!(structured_row_object(&row)["bestSpan"], "Body first.");
    }
}

#[test]
fn span_text_equal_to_subject_renders_dash() {
    let mut row = row();
    row.subject = Some("Same words".to_owned());
    row.span_text = Some("Same  words".to_owned());
    assert_eq!(render_s1_row(&row).split(" · ").nth(2), Some("-"));
    assert_eq!(render_s2_row(&row).split(" · ").nth(2), Some("-"));
    assert!(structured_row_object(&row).get("bestSpan").is_none());
}
