use std::fs;

use crate::support::{create_plaintext_estate, describe, run, Scratch, ESTATE};

#[test]
fn estate_only_route_resumes_keyword_reindex_once() {
    let scratch = Scratch::new();
    create_plaintext_estate(&scratch);
    let file = scratch.database().parent().unwrap().join("upgrade-owed.json");
    fs::write(&file, br#"{"owed":{"ssc-facts-backfill":["keyword-reindex"]},"version":1}"#).unwrap();

    let first = run(&scratch, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(first.status.success(), "first upgrade: {}", describe(&first));
    let stdout = String::from_utf8_lossy(&first.stdout);
    assert!(stdout.contains("  ↻ ssc facts: an earlier upgrade stopped before this step finished; the work it owed runs now"), "{}", describe(&first));
    assert!(stdout.contains("  … ssc facts: no drawer gained facts this run; rebuilding the keyword (BM25) documents of every indexed drawer, as the earlier upgrade owed; no vector is re-embedded"), "{}", describe(&first));
    assert!(stdout.lines().any(|line| line.starts_with("  ✓ ssc facts: 0 drawer(s) written; ")), "{}", describe(&first));
    assert!(!file.exists());

    let second = run(&scratch, &["upgrade", "--backfill-only", "--db", ESTATE]);
    assert!(second.status.success(), "second upgrade: {}", describe(&second));
    let stdout = String::from_utf8_lossy(&second.stdout);
    assert!(stdout.contains("  ✓ ssc facts: every drawer already carries its facts"), "{}", describe(&second));
    assert!(!stdout.contains("↻ ssc facts"));
    assert!(!stdout.contains("rebuilding the keyword"));
    assert!(!file.exists());
}
