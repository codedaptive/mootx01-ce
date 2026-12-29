// codechi:test zut
use super::*;

const VOCAB: &str = "[UNK]\n[SEP]\nhello\n[PAD]\nworld\n##s\n[CLS]\n";

fn vocab(text: &str) -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), text).unwrap();
    file
}

#[test]
fn word_piece_ids_load_needs_cls_sep_and_pad() {
    let rows: [(&str, &str, Option<u32>); 4] = [
        ("full vocab", VOCAB, Some(3)),
        ("no [PAD]", "[UNK]\n[SEP]\nhello\n[CLS]\n", None),
        ("no [CLS]", "[PAD]\n[UNK]\n[SEP]\nhello\n", None),
        ("no [SEP]", "[PAD]\n[UNK]\n[CLS]\nhello\n", None),
    ];
    for (case, text, pad) in rows {
        let file = vocab(text);
        assert_eq!(WordPieceIds::load(file.path()).ok().map(|ids| ids.pad_id()), pad, "{case}");
    }
    assert!(WordPieceIds::load(Path::new("/nonexistent/word-piece-ids/vocab.txt")).is_err());
}

#[test]
fn word_piece_ids_wraps_content_in_cls_and_sep() {
    let file = vocab(VOCAB);
    let ids = WordPieceIds::load(file.path()).unwrap();
    let rows: [(&str, Vec<u32>); 4] = [
        ("Hello worlds", vec![6, 2, 4, 5, 1]),
        ("", vec![6, 1]),
        ("hello xyz", vec![6, 2, 0, 1]),
        ("[CLS]", vec![6, 0, 0, 0, 1]),
    ];
    for (text, expected) in rows {
        assert_eq!(ids.ids(text), Ok(expected), "{text:?}");
    }
}
