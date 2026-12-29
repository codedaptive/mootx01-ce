// codechi:test zut
// config_json_tests.rs — the readability rule's vectors.
//
// This file is the body of the `tests` module of config_json.rs, wired by
// `#[cfg(test)] #[path = "config_json_tests.rs"] mod tests;`, so `super` is
// `config_json`. The vectors are copied from the shipped rule's conformance
// tests, so this copy answers every vector the way the shipped rule does:
//   - packages/kits/FactExtractionKit/rust/tests/fact_router_conformance.rs
//     :146-176 (well_formed_text_is_what_both_parsers_read_alike) and
//     :85-89 (the five repeated-key checks).
//   - Swift twin: ConfigJSONTextTests, which carries the same lists from
//     packages/kits/FactExtractionKit/Tests/FactExtractionKitTests/FactFinderRouterConformanceTests.swift
//     :182-211 and :298-302.
// Only the names differ from the shipped file: json_is_well_formed becomes
// is_well_formed, json_has_duplicate_keys becomes has_duplicate_keys, and
// fact_extraction_kit::JSON_MAXIMUM_NESTING becomes MAXIMUM_NESTING.

use super::*;

/// Shipped: `well_formed_text_is_what_both_parsers_read_alike`
/// (fact_router_conformance.rs:146-176). Swift: `wellFormedTextIsWhatBothParsersReadAlike`.
#[test]
fn well_formed_text_is_what_both_parsers_read_alike() {
    let limit = MAXIMUM_NESTING;
    let nested = format!("{}{}", "[".repeat(limit + 1), "]".repeat(limit + 1));
    let at_limit = format!("{}{}", "[".repeat(limit), "]".repeat(limit));
    let utf16: Vec<u8> = r#"{"a":1}"#.encode_utf16().flat_map(u16::to_le_bytes).collect();
    for bad in [utf16, vec![0xEF, 0xBB, 0xBF, b'{', b'}'], br#"{"a":1,}"#.to_vec(), b"[1,]".to_vec(),
                vec![b'{', 0x01, b'}'], vec![b'{', 0xFF, b'}'], nested.into_bytes(),
                // Grammar a struct decoder skips in an unknown field: the strict parse refuses it.
                br#"{"a":1.}"#.to_vec(), br#"{"a":01}"#.to_vec(), br#"{"a":"\x41"}"#.to_vec(), b"{\"a\"}".to_vec(),
                // Numbers past the bounds, which the rule refuses.
                br#"{"a":-1e400}"#.to_vec(), br#"{"a":-1e309}"#.to_vec(), br#"{"a":1e301}"#.to_vec(),
                format!("[{}]", "9".repeat(200)).into_bytes(), b"[1e-1000]".to_vec(),
                format!("[0.{}1]", "0".repeat(150)).into_bytes(), b"[0.123456789012345678]".to_vec(),
                b"[123456789012345678]".to_vec(), b"[0.0000000000000000000000001]".to_vec(),
                // With an exponent: more than 17 digit characters, or an exponent past 4 characters.
                b"[0.000000000000000001e-200]".to_vec(), b"[0.051348459678647693e256]".to_vec(), b"[1e+0300]".to_vec(),
                b"[1e00001]".to_vec(), b"[1.5e-0001]".to_vec(),
                // Zero with an exponent.
                b"[0e1]".to_vec(), b"[0.00e5]".to_vec(), b"[-0e5]".to_vec()] {
        assert!(!is_well_formed(&bad), "{:?}", &bad[..bad.len().min(12)]);
    }
    for good in [r#"{"a":",}]","b":[1,2]}"#.to_string(), "{\n\t\"a\": 1\r\n}".to_string(), at_limit,
                 r#"{"a":"\"[,]"}"#.to_string(),
                 r#"[1e-300,-1e280,0.2,0.046124636818171603,12345678901234567,0.0,-0,1E+2,"1e400"]"#.to_string(),
                 r#"[1e0300,1e+001,0.1234567890123456e-5]"#.to_string()] {
        assert!(is_well_formed(good.as_bytes()), "{good:.40}");
    }
    // A key whose escape does not decode answers true: its repeats cannot be compared.
    assert!(has_duplicate_keys(br#"{"\q":1}"#));
    assert!(!has_duplicate_keys(br#"{"a":1,"b":2}"#));
}

/// Shipped: the five repeated-key checks at fact_router_conformance.rs:85-89,
/// inside `repeated_keys_ids_and_unknown_templates_are_refused`.
#[test]
fn repeated_keys_are_refused_and_distinct_keys_are_not() {
    let dup = |text: &str| has_duplicate_keys(text.as_bytes());
    assert!(dup(r#"{"a":1,"a":2}"#));
    assert!(dup(r#"{"a":1,"\u0061":2}"#)); // the same key once unescaped
    assert!(dup(r#"{"x":[{"b":1},{"c":{"d":1,"d":2}}]}"#)); // in a nested object
    assert!(!dup(r#"{"a":{"a":1},"b":["a","a"],"c":"a"}"#)); // other objects, array strings, values
    assert!(!dup(r#"{"e\u0301":1,"\u00e9":2}"#)); // canonically equivalent, distinct bytes
}

/// Readable is well-formed text with no repeated key. It is about the text, not
/// the shape: an array is readable, and empty or blank text is not.
#[test]
fn readable_is_well_formed_text_without_a_repeated_key() {
    assert!(!is_readable(b""));
    assert!(!is_readable(b"  \n"));
    assert!(!is_readable(br#"{"a":1,"a":2}"#));
    assert!(is_readable(br#"{"a":1}"#));
    assert!(is_readable(b"[1]"));
}

/// The nesting bound is the shipped `JSON_MAXIMUM_NESTING` in FactExtractionKit's `fact_router.rs`, 64.
#[test]
fn maximum_nesting_is_the_shipped_bound() {
    assert_eq!(MAXIMUM_NESTING, 64);
}
