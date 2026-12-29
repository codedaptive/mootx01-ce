// codechi:test rit
// brain/enrichment_stage/enrichment_stage_tests.rs — the trailer, ssc_facts
// and query-anchor tests.

use super::*;

#[test]
fn empty_when_nothing_anchors() {
    assert_eq!(enrichment_trailer(""), "");
    assert_eq!(enrichment_trailer("ok so um yeah"), "");
}

#[test]
// slow: enrichment_trailer reaches eidetic_lib::lookup, the first FDC call loads the bundled classifier once per process.
fn trailer_shape_and_determinism() {
    let content = "I finally finished my first full screenplay and printed it last Friday.";
    let t = enrichment_trailer(content);
    if !t.is_empty() {
        // Trailer still uses grammar-v1 delimiters (ContextDistillLib path).
        assert!(t.starts_with(" (*[ "));
        assert!(t.ends_with(" ]*)"));
    }
    // Determinism: same input, same output.
    assert_eq!(t, enrichment_trailer(content));
}

/// Golden pin (cross-port conformance vector).
///
/// "Where is Rio de Janeiro?" → QID Q8678, no FDC code.
/// The phrase "rio de janeiro" is in QIDFacts and anchors via the
/// phrase-first pass before any single-noun pass is attempted.
/// Neither port may change this output without cross-port re-pinning.
#[test]
fn query_anchor_golden_pin_m4() {
    let (udc, qid) = query_anchor("Where is Rio de Janeiro?");
    assert_eq!(qid, "Q8678", "golden pin: expected QID Q8678 for 'rio de janeiro'");
    assert_eq!(udc, "", "golden pin: phrase-anchored query carries no FDC code");
    assert!(!qid.is_empty(), "golden pin: QID must be non-empty");
}

#[test]
fn query_anchor_first_noun() {
    // Selection-logic pin without pinning HMM word classes: compute the
    // first token that satisfies the categorizer's own predicate chain,
    // then assert query_anchor picked exactly that token's anchor.
    let text = "tell me about the painting guitar camera";
    let tokens: Vec<String> = text
        .split(|c: char| !c.is_alphabetic())
        .filter(|t| !t.is_empty())
        .map(|t| t.to_lowercase())
        .collect();
    let expected = tokens
        .iter()
        .filter(|t| t.chars().count() >= MIN_NOUN_LENGTH && !STOPWORDS.contains(&t.as_str()))
        .filter(|t| lattice_lib::word_class_table::word_class_no_record(t) == lattice_lib::WordClass::Noun)
        .map(|t| eidetic_lib::lookup(t))
        .find(|a| !a.code.is_empty() && a.code != "000");
    let (udc, qid) = query_anchor(text);
    match &expected {
        Some(a) => {
            assert_eq!(udc, a.code);
            assert_eq!(qid, a.wikidata_qid.clone().unwrap_or_default());
        }
        None => assert!(udc.is_empty() && qid.is_empty()),
    }
    // The fixture is chosen so at least one noun anchors — if the canon
    // ever stops anchoring all three, this pin must be re-fixtured.
    assert!(expected.is_some());
}

#[test]
fn query_anchor_unanchorable_is_empty() {
    let (udc, qid) = query_anchor("the and was were yeah okay");
    assert!(udc.is_empty() && qid.is_empty());
}

#[test]
// slow: enrichment_trailer reaches eidetic_lib::lookup, the first FDC call loads the bundled classifier once per process.
fn stopwords_never_anchor() {
    let t = enrichment_trailer("The idea is that they have been with you and them about it.");
    assert!(!t.contains("entity: the"));
    assert!(!t.contains("entity: they"));
}

#[test]
// slow: enrichment_trailer reaches eidetic_lib::lookup, the first FDC call loads the bundled classifier once per process.
fn multi_word_anchoring() {
    let t = enrichment_trailer("We got back from an awesome trip to Rio de Janeiro yesterday.");
    assert!(t.contains("entity: rio de janeiro"), "{t}");
    assert!(t.contains("country: brazil"), "{t}");
    assert!(!t.contains("entity: rio,") && !t.contains("entity: janeiro"));
}

#[test]
fn facts_capped_and_deduplicated() {
    let long = ["painting music travel robot guitar camera festival"; 5].join(" ");
    let t = enrichment_trailer(&long);
    if !t.is_empty() {
        let inner = &t[" (*[ ".len()..t.len() - " ]*)".len()];
        let pairs: Vec<&str> = inner.split(',').map(str::trim).collect();
        assert!(pairs.len() <= ENRICHMENT_MAX_FACTS);
        let set: std::collections::HashSet<&str> = pairs.iter().copied().collect();
        assert_eq!(set.len(), pairs.len());
    }
}

// facts() API tests (ssc_facts column path)
#[test]
// slow: facts reaches eidetic_lib::lookup, the first FDC call loads the bundled classifier once per process.
fn facts_place_carries_country() {
    // The word-class path anchors the capitalised token through its QID and
    // emits the country fact after the place fact.
    let f = facts("We got back from an awesome trip to Rio de Janeiro yesterday.").unwrap_or_default();
    assert!(f.contains("place: rio"), "{f}");
    assert!(f.contains("country: brazil"), "{f}");
}

#[test]
// slow: facts reaches eidetic_lib::lookup, the first FDC call loads the bundled classifier once per process.
fn facts_evaluative_adjectives_blocked() {
    // Failure mode: stop list missing "good" → "entity: good" appears.
    let content = "We met Sarah at the Louvre on Tuesday, it was good";
    let f = facts(content);
    if let Some(f) = f {
        assert!(!f.contains("entity: good"), "evaluative adjective leaked: {f}");
    }
}

#[test]
// slow: facts reaches eidetic_lib::lookup, the first FDC call loads the bundled classifier once per process.
fn facts_returns_bare_pairs_no_delimiters() {
    // facts() must never include (*[ ]*) delimiters — those belong to enrichment_trailer.
    let content = "We visited the Louvre in Paris last Tuesday.";
    if let Some(f) = facts(content) {
        assert!(!f.contains("(*["), "delimiter leaked into facts: {f}");
        assert!(!f.contains("]*)"), "delimiter leaked into facts: {f}");
    }
}

#[test]
fn facts_none_when_nothing_anchors() {
    assert_eq!(facts(""), None);
    assert_eq!(facts("ok so um yeah"), None);
}
