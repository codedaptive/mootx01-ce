// codechi:test zit
use crate::cross_encoder_prompt_format::CrossEncoderPromptFormat::{ChunkmaxV1, ChunkmaxV2};
use crate::cross_encoder_judge_text::split_sentences;

#[test]
fn v2_cuts_after_a_full_width_ender_next_to_ascii_cuts() {
    for (text, expected) in [
        ("Done. \u{3002}x", vec!["Done.", "\u{3002}", "x"]),
        ("a.\u{3002} b", vec!["a.\u{3002}", "b"]),
        ("x?! \u{3002}y", vec!["x?!", "\u{3002}", "y"]),
        ("\u{3002}", vec!["\u{3002}"]),
    ] {
        assert_eq!(split_sentences(text, ChunkmaxV2), expected, "{text:?}");
    }
}

#[test]
fn v2_drops_any_python_white_space_after_a_full_width_ender() {
    assert_eq!(split_sentences("a\u{3002}\u{2003}\u{85}b", ChunkmaxV2), ["a\u{3002}", "b"]);
    assert_eq!(split_sentences("a\u{FF1B}\tb\u{3002}", ChunkmaxV2), ["a\u{FF1B}", "b\u{3002}"]);
    assert_eq!(split_sentences("end\u{3002}\n\n \u{6B21}", ChunkmaxV2), ["end\u{3002}", "\n", "\n", "\u{6B21}"]);
}

#[test]
fn v1_does_not_cut_at_a_full_width_ender() {
    assert_eq!(split_sentences("a\u{FF1B}\tb\u{3002}", ChunkmaxV1), ["a\u{FF1B}\tb\u{3002}"]);
}

#[test]
fn id_names_chunkmax_v1() {
    assert_eq!(ChunkmaxV1.id(), "cross-encoder-nli-chunkmax-v1");
}

#[test]
fn id_names_chunkmax_v2() {
    assert_eq!(ChunkmaxV2.id(), "cross-encoder-nli-chunkmax-v2");
}

#[test]
fn cut_line_v1_splits_after_ascii_ender_and_whitespace() {
    assert_eq!(ChunkmaxV1.cut_line("A b. C d"), ["A b.", "C d"]);
}

#[test]
fn cut_line_v1_keeps_ascii_ender_without_whitespace() {
    assert_eq!(ChunkmaxV1.cut_line("a.b"), ["a.b"]);
}

#[test]
fn cut_line_v1_keeps_full_width_ender_with_whitespace() {
    assert_eq!(ChunkmaxV1.cut_line("a。 b"), ["a。 b"]);
}

#[test]
fn cut_line_v2_splits_after_full_width_ender_without_whitespace() {
    assert_eq!(ChunkmaxV2.cut_line("a。b"), ["a。", "b"]);
}

#[test]
fn cut_line_keeps_trailing_ascii_ender_without_whitespace() {
    for format in [ChunkmaxV1, ChunkmaxV2] {
        assert_eq!(format.cut_line("a."), ["a."]);
    }
}

#[test]
fn cut_line_ascii_ender_with_trailing_whitespace_leaves_empty_piece() {
    for format in [ChunkmaxV1, ChunkmaxV2] {
        assert_eq!(format.cut_line("a.  "), ["a.", ""]);
    }
}

#[test]
fn cut_line_v2_trailing_full_width_ender_leaves_empty_piece() {
    assert_eq!(ChunkmaxV2.cut_line("a。"), ["a。", ""]);
}

#[test]
fn cut_line_does_not_strip_pieces() {
    assert_eq!(ChunkmaxV2.cut_line(" a。 b "), [" a。", "b "]);
}
