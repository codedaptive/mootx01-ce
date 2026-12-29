use crate::xlm_pin_fixture::*;
use base64::{engine::general_purpose::STANDARD, Engine};
use model_runtime_kit::check_xlm_tokenizer_pin;

const AS: &str = "Expected the XLM-R 250002 Unigram/precompiled asset";
const PT: &str = "Unsupported pre-tokenization, truncation or padding";
const AP: &str = "Unsupported added tokens or post-processor";
const TC: &str = "Truncated charsmap";
const TL: &str = "Invalid charsmap trie length";
const RT: &str = "Invalid charsmap replacement text";
const UV: &str = "Invalid Unigram vocabulary";
const S_FLAGS: &str = r#""content":"<s>","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true"#;
const S_FLAGS_PREFIX: &str = r#""content":"<s>","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"#;

pub enum Mutation {
    Pinned,
    Text(&'static str, String),
    Charsmap(Vec<u8>),
    CharsmapLiteral(&'static str),
    CharsmapTail(Vec<u8>, &'static str, &'static str),
}

pub enum Expect {
    Accept,
    Refuse(String),
    RefuseAny,
}

fn flags(piece: &str) -> Expect {
    Expect::Refuse(format!("Unsupported added-token behavior for {piece}"))
}

fn refuse(message: &str) -> Expect {
    Expect::Refuse(message.to_owned())
}

fn text(find: &'static str, replace: &str) -> Mutation {
    Mutation::Text(find, replace.to_owned())
}

pub fn pin_rows() -> Vec<(&'static str, Mutation, Expect)> {
    use Expect::{Accept, RefuseAny};
    use Mutation::{Charsmap, CharsmapLiteral, CharsmapTail, Pinned};
    vec![
        ("pinned", Pinned, Accept),
        ("prefix_space_true", text(METASPACE, r#""add_prefix_space":true,"prepend_scheme":"always""#), Accept),
        ("prepend_first", text(r#""prepend_scheme":"always""#, r#""prepend_scheme":"first""#), refuse(PT)),
        ("prepend_never", text(r#""prepend_scheme":"always""#, r#""prepend_scheme":"never""#), refuse(PT)),
        ("prefix_space_false", text(METASPACE, r#""add_prefix_space":false,"prepend_scheme":"always""#), refuse(PT)),
        ("prefix_space_null", text(METASPACE, r#""add_prefix_space":null,"prepend_scheme":"always""#), refuse(PT)),
        ("replacement", text(r#""replacement":"▁""#, r#""replacement":"_""#), refuse(PT)),
        ("sequence_type", text(r#""type":"Sequence""#, r#""type":"Seq""#), refuse(PT)),
        ("one_step", text(r#"{"type":"WhitespaceSplit"},"#, ""), refuse(PT)),
        ("first_step", text(r#"{"type":"WhitespaceSplit"}"#, r#"{"type":"Whitespace"}"#), refuse(PT)),
        ("truncation_set", text(r#""truncation":null"#, r#""truncation":{}"#), refuse(PT)),
        ("padding_set", text(r#""padding":null"#, r#""padding":{}"#), refuse(PT)),
        ("truncation_absent", text(r#""truncation":null,"#, ""), refuse(PT)),
        ("model_type", text(r#""type":"Unigram""#, r#""type":"BPE""#), refuse(AS)),
        ("unk_id", text(r#""unk_id":3"#, r#""unk_id":0"#), refuse(AS)),
        ("vocab_250001", text(r#"["一7",-10.0],"#, ""), refuse(AS)),
        ("byte_fallback", text(r#""byte_fallback":false"#, r#""byte_fallback":true"#), refuse(AS)),
        ("normalizer_type", text(r#""type":"Precompiled""#, r#""type":"NFKC""#), refuse(AS)),
        ("charsmap_not_base64", CharsmapLiteral("!!!!"), refuse(AS)),
        ("four_added", text(r#",{"id":250001,"content":"<mask>","single_word":false,"lstrip":true,"rstrip":false,"normalized":false,"special":true}"#, ""), refuse(AP)),
        ("post_type", text(r#""type":"TemplateProcessing""#, r#""type":"RobertaProcessing""#), refuse(AP)),
        ("single_sequence", text(r#"{"Sequence":{"id":"A","type_id":0}}"#, r#"{"Sequence":{"id":"B","type_id":0}}"#), refuse(AP)),
        ("single_first", text(r#"{"SpecialToken":{"id":"<s>","type_id":0}}"#, r#"{"SpecialToken":{"id":"</s>","type_id":0}}"#), refuse(AP)),
        ("mask_lstrip", text(r#""lstrip":true"#, r#""lstrip":false"#), flags("<mask>")),
        ("s_lstrip", text(r#""content":"<s>","single_word":false,"lstrip":false"#, r#""content":"<s>","single_word":false,"lstrip":true"#), flags("<s>")),
        ("pad_id", text(r#"{"id":1,"content":"<pad>""#, r#"{"id":5,"content":"<pad>""#), flags("<pad>")),
        ("eos_single_word", text(r#""content":"</s>","single_word":false"#, r#""content":"</s>","single_word":true"#), flags("</s>")),
        ("unk_normalized", text(r#""content":"<unk>","single_word":false,"lstrip":false,"rstrip":false,"normalized":false"#, r#""content":"<unk>","single_word":false,"lstrip":false,"rstrip":false,"normalized":true"#), flags("<unk>")),
        ("s_special", text(S_FLAGS, &format!(r#"{S_FLAGS_PREFIX}"special":false"#)), flags("<s>")),
        ("s_rstrip", text(r#""content":"<s>","single_word":false,"lstrip":false,"rstrip":false"#, r#""content":"<s>","single_word":false,"lstrip":false,"rstrip":true"#), flags("<s>")),
        ("s_rstrip_absent", text(r#""content":"<s>","single_word":false,"lstrip":false,"rstrip":false,"#, r#""content":"<s>","single_word":false,"lstrip":false,"#), flags("<s>")),
        ("vocab_s", text(r#"["<s>",0.0]"#, r#"["<S>",0.0]"#), refuse("Unexpected special token <s>")),
        ("vocab_mask", text(r#"["<mask>",0.0]"#, r#"["<MASK>",0.0]"#), refuse("Unexpected special token <mask>")),
        ("charsmap_short", Charsmap(vec![0, 4, 0, 0, 0, 0, 0]), refuse(TC)),
        ("trie_zero", Charsmap(charsmap_bytes([0, 0, 0, 0], 1025, &[])), refuse(TL)),
        ("trie_unaligned", Charsmap(charsmap_bytes([0xFE, 0x03, 0, 0], 1025, &[])), refuse(TL)),
        ("trie_too_long", Charsmap(charsmap_bytes([0x04, 0x04, 0, 0], 1025, &[])), refuse(TL)),
        ("strings_unterminated", Charsmap(charsmap_bytes([0, 4, 0, 0], 1024, &[0x41])), refuse(RT)),
        ("strings_not_utf8", Charsmap(charsmap_bytes([0, 4, 0, 0], 1024, &[0xFF, 0x00])), refuse(RT)),
        ("empty_piece", text(r#"["一7",-10.0]"#, r#"["",-10.0]"#), refuse(UV)),
        ("score_overflow", text(r#"["一7",-10.0]"#, r#"["一7",1e999]"#), RefuseAny),
        ("model_absent", text(r#""model":{"#, r#""modelx":{"#), RefuseAny),
        ("edge_special_1", text(S_FLAGS, &format!(r#"{S_FLAGS_PREFIX}"special":1"#)), Accept),
        ("edge_special_2", text(S_FLAGS, &format!(r#"{S_FLAGS_PREFIX}"special":2"#)), flags("<s>")),
        ("edge_lstrip_0", text(r#""content":"<s>","single_word":false,"lstrip":false"#, r#""content":"<s>","single_word":false,"lstrip":0"#), Accept),
        ("edge_prefix_space_1", text(METASPACE, r#""add_prefix_space":1,"prepend_scheme":"always""#), Accept),
        ("edge_pad_id_true", text(r#"{"id":1,"content":"<pad>""#, r#"{"id":true,"content":"<pad>""#), Accept),
        ("edge_pad_id_float", text(r#"{"id":1,"content":"<pad>""#, r#"{"id":1.0,"content":"<pad>""#), Accept),
        ("edge_unk_id_float", text(r#""unk_id":3"#, r#""unk_id":3.0"#), Accept),
        ("edge_byte_fallback_0", text(r#""byte_fallback":false"#, r#""byte_fallback":0"#), RefuseAny),
        ("charsmap_padded", Charsmap(charsmap_bytes([0, 4, 0, 0], 1026, &[])), Accept),
        ("edge_base64_trailing_bits", CharsmapTail(charsmap_bytes([0, 4, 0, 0], 1026, &[]), "AA==", "AB=="), refuse(AS)),
        ("edge_base64_unpadded", CharsmapTail(charsmap_bytes([0, 4, 0, 0], 1026, &[]), "==", ""), refuse(AS)),
    ]
}

fn mutate(base: &str, mutation: &Mutation) -> Result<String, String> {
    match mutation {
        Mutation::Pinned => Ok(base.to_owned()),
        Mutation::Text(find, replace) => replacing_once(base, find, replace),
        Mutation::Charsmap(bytes) => replacing_once(base, &pinned_charsmap(), &STANDARD.encode(bytes)),
        Mutation::CharsmapLiteral(literal) => replacing_once(base, &pinned_charsmap(), literal),
        Mutation::CharsmapTail(bytes, tail, replace) => {
            let encoded = STANDARD.encode(bytes);
            let head = encoded.strip_suffix(tail).ok_or(format!("charsmap does not end {tail}"))?;
            replacing_once(base, &pinned_charsmap(), &format!("{head}{replace}"))
        }
    }
}

pub fn row_failure(base: &str, id: &str, mutation: &Mutation, expect: &Expect) -> Option<String> {
    let asset = match mutate(base, mutation) {
        Ok(asset) => asset,
        Err(e) => return Some(format!("{id}: {e}")),
    };
    let path = write_fixture(id, &asset);
    let result = check_xlm_tokenizer_pin(&path);
    std::fs::remove_file(&path).unwrap();
    let passed = match (expect, &result) {
        (Expect::Accept, Ok(())) | (Expect::RefuseAny, Err(_)) => true,
        (Expect::Refuse(message), Err(actual)) => actual == message,
        _ => false,
    };
    (!passed).then(|| format!("{id}: got {result:?}"))
}
