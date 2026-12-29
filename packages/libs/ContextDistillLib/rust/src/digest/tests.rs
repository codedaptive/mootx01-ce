// codechi:test zit
//! Unit tests for the digest module.

use super::estimate_tokens::estimate_tokens;
use super::source_digest::source_digest;
use super::split_enrichment::split_enrichment;

#[test]
fn test_source_digest_ascii() {
    // Known SHA-256: echo -n "hello" | sha256sum
    let d = source_digest("hello");
    assert_eq!(
        d,
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
    );
}

#[test]
fn test_source_digest_empty() {
    let d = source_digest("");
    assert_eq!(
        d,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn test_estimate_tokens_empty() {
    assert_eq!(estimate_tokens(""), 0);
}

#[test]
fn test_estimate_tokens_whitespace_only() {
    assert_eq!(estimate_tokens("   "), 0);
}

#[test]
fn test_estimate_tokens_one_word() {
    // words=1, bytes=5: (3*5 + 16*1 + 12) // 24 = (15+16+12)//24 = 43//24 = 1
    assert_eq!(estimate_tokens("hello"), 1);
}

#[test]
fn test_split_enrichment_no_trailer() {
    let (body, trailer) = split_enrichment("Hello world");
    assert_eq!(body, "Hello world");
    assert_eq!(trailer, "");
}

#[test]
fn test_split_enrichment_with_trailer() {
    let text = "Some content (*[ key: value ]*)";
    let (body, trailer) = split_enrichment(text);
    assert_eq!(body, "Some content");
    assert_eq!(trailer, "(*[ key: value ]*)");
}

#[test]
fn test_split_enrichment_with_trailing_whitespace() {
    let text = "Body text (*[ key: value ]*)   ";
    let (body, trailer) = split_enrichment(text);
    assert_eq!(body, "Body text");
    assert_eq!(trailer, "(*[ key: value ]*)");
}
