// codechi:test zit
use locus_kit::encoder_model_store::{EncoderModelRow, Pooling};

fn row(active: bool) -> EncoderModelRow {
    EncoderModelRow::new(
        "model-w60".into(), "revision".into(), 384, "query ".into(),
        "document ".into(), Pooling::Cls, "vocab-hash".into(), 60, 2, 32, 512, active,
    )
}

fn bitmap_row(state_bitmap: i64) -> EncoderModelRow {
    EncoderModelRow {
        model_id: "model".into(), model_version: "r1".into(), dim: 384, query_prefix: "".into(),
        doc_prefix: "".into(), pooling: Pooling::Mean, tokenizer_hash: "hash".into(), window_words: 60,
        overlap_divisor: 2, max_spans: 32, max_sequence: 256, state_bitmap,
    }
}

#[test]
fn new_active_row_preserves_every_argument() {
    let row = row(true);
    assert_eq!(row.model_id, "model-w60");
    assert_eq!(row.model_version, "revision");
    assert_eq!(row.dim, 384);
    assert_eq!(row.query_prefix, "query ");
    assert_eq!(row.doc_prefix, "document ");
    assert_eq!(row.pooling, Pooling::Cls);
    assert_eq!(row.tokenizer_hash, "vocab-hash");
    assert_eq!(row.window_words, 60);
    assert_eq!(row.overlap_divisor, 2);
    assert_eq!(row.max_spans, 32);
    assert_eq!(row.max_sequence, 512);
    assert!(row.is_active());
}

#[test]
fn active_flag_and_boolean_constructors() {
    assert_eq!(EncoderModelRow::ACTIVE_FLAG, 1);
    let inactive = row(false);
    assert_eq!(inactive.state_bitmap, 0);
    assert!(!inactive.is_active());
    let active = row(true);
    assert_eq!(active.state_bitmap, 1);
    assert!(active.is_active());
}

#[test]
fn bitmap_controls_active() {
    let cases: [(i64, bool); 8] = [
        (0, false), (1, true), (2, false), (3, true), (4, false), (5, true),
        (0x7FFF_FFFF_FFFF_FFFE, false), (0x7FFF_FFFF_FFFF_FFFF, true),
    ];
    for (bitmap, expected) in cases {
        let row = bitmap_row(bitmap);
        assert_eq!(row.state_bitmap, bitmap, "bitmap {bitmap:#x}");
        assert_eq!(row.is_active(), expected, "bitmap {bitmap:#x}");
    }
}

#[test]
fn equality_includes_all_bitmap_bits() {
    assert_eq!(bitmap_row(3), bitmap_row(3));
    assert_ne!(bitmap_row(3), bitmap_row(1));
    assert_ne!(bitmap_row(2), bitmap_row(0));
}
