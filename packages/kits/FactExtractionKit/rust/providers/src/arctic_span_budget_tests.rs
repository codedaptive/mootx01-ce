// codechi:test zit
use super::*;

#[test]
fn span_budget_2046() {
    let vocab = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(vocab.path(), "[UNK]\nword\n").unwrap();
    let tokenizer = wordpiece_split_tokenizer(vocab.path()).unwrap();
    let cases = [
        ("510_content_tokens", 510, 510, Some(2549)),
        ("limit_2047", 1, 2047, None),
        ("limit_0", 1, 0, None),
        ("1000_content_tokens", 1000, 2046, Some(4999)),
    ];
    let mut failed = Vec::new();
    for (name, words, limit, expected) in cases {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let text = vec!["word"; words].join(" ");
            let result = split_source(&tokenizer, &text, limit);
            if let Some(end) = expected {
                assert!(result.is_ok(), "{name}: expected one span, got {result:?}");
                let spans = result.unwrap();
                assert_eq!(spans.len(), 1, "{name}: span count");
                assert_eq!(spans[0].text, text, "{name}: span text");
                assert_eq!((spans[0].start_scalar, spans[0].end_scalar), (0, end), "{name}: span bounds");
            } else {
                assert_eq!(result.err().as_deref(), Some("invalid selector token budget"), "{name}");
            }
        }));
        match outcome {
            Ok(()) => eprintln!("{name}: passed"),
            Err(_) => {
                eprintln!("{name}: failed");
                failed.push(name);
            }
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
