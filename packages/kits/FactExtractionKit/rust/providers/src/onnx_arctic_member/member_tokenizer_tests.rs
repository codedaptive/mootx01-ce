// codechi:test zit
use super::*;
use crate::onnx_arctic_member::test_support::{pinned_xlm_r_asset, VOCAB, WORD_PIECE_JSON};

fn member(files: &[(&str, &str)]) -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    for (name, text) in files {
        std::fs::write(directory.path().join(name), text).unwrap();
    }
    directory
}

#[test]
fn member_tokenizer_loads_one_tokenizer_file() {
    let pinned = pinned_xlm_r_asset();
    let unk_zero = pinned.replacen(r#""unk_id":3"#, r#""unk_id":0"#, 1);
    let rows: [(&str, Vec<(&str, &str)>, Option<u32>); 7] = [
        ("vocab.txt alone", vec![("vocab.txt", VOCAB)], Some(0)),
        ("both files", vec![("vocab.txt", VOCAB), ("tokenizer.json", "{}")], None),
        ("neither file", vec![("config.json", "{}")], None),
        ("vocab.txt without [CLS]", vec![("vocab.txt", "[PAD]\n[UNK]\n[SEP]\nhello\n")], None),
        ("pinned XLM-R tokenizer.json", vec![("tokenizer.json", &pinned)], Some(1)),
        ("unpinned WordPiece tokenizer.json", vec![("tokenizer.json", WORD_PIECE_JSON)], None),
        ("pinned asset with unk_id 0", vec![("tokenizer.json", &unk_zero)], None),
    ];
    for (case, files, pad) in rows {
        let directory = member(&files);
        match MemberTokenizer::load(directory.path()) {
            Ok(tokenizer) => assert_eq!(Some(tokenizer.pad_id()), pad, "{case}"),
            Err(reason) => assert!(pad.is_none() && reason == "invalid Arctic finder member", "{case}: {reason}"),
        }
    }
}
