// codechi:test zit
use super::*;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_zero_token_newline_item_still_closes_its_chunk_before_a_long_sentence() {
    // checker_text.pack_chunks(['\n', 'long'], 400, count) with count('\n') = 0 and count('long') = 401:
    // `cur` holds '\n', 0 + 401 > 400, so '\n' is closed as a chunk of its own.
    let count = |s: &str| if s == "\n" { 0 } else { 401 };
    assert_eq!(pack_chunks(&strings(&["\n", "long"]), 400, count), strings(&["\n", "long"]));
    assert_eq!(pack_chunks(&[], 400, count), strings(&[""]));
}

#[test]
fn a_line_splits_only_at_white_space_after_sentence_punctuation() {
    let v1 = CrossEncoderPromptFormat::ChunkmaxV1;
    assert_eq!(split_sentences("Dr. Smith went?! Yes.\u{3000} \tNext", v1), strings(&["Dr.", "Smith went?!", "Yes.", "Next"]));
    assert_eq!(split_sentences("a.b c\n\n x ", v1), strings(&["a.b c", "\n", "\n", "x"]));
    assert_eq!(split_sentences(" \n\u{1C}", v1), Vec::<String>::new());
}

#[test]
fn the_feed_pads_to_max_tokens_and_masks_the_padding() {
    assert_eq!(padded_feed(&[1, 7, 2], 5, 0), (vec![1, 7, 2, 0, 0], vec![1, 1, 1, 0, 0]));
}
