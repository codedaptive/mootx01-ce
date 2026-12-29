// codechi:test rit
use super::*;

#[test]
fn check_selector_source_window_refuses_over_512_ids_with_cls_and_sep() {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), "[PAD]\n[UNK]\n[CLS]\n[SEP]\nhi\nhel\n##lo\n").unwrap();
    let ids = WordPieceIds::load(file.path()).unwrap();
    let refused = || Err(FactExtractionError::InvalidRequest("selector source exceeds 512 tokens".into()));
    let rows: [(&str, usize, Result<(), FactExtractionError>); 3] = [
        ("hi", 510, Ok(())),
        ("hi", 511, refused()),
        ("hello", 510, refused()),
    ];
    for (word, count, expected) in rows {
        let text = vec![word; count].join(" ");
        assert_eq!(check_selector_source_window(&ids, &text), expected, "{count} x {word}");
    }
}
