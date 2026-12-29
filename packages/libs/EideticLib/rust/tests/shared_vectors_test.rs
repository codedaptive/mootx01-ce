// codechi:test rit
// shared_vectors_test.rs — EideticLib Rust cross-port conformance gates for the
// vector files that are not lookup vectors.
//
//   grammar_vectors.json      SPEC I-8 / C-4   FDC code grammar
//   segmenter_vectors.json    SPEC I-9 / C-11  delimiter segmentation
//   code_state_vectors.json   SPEC I-11        LatticeCodeState wire form
//   word_class_vectors.json   (no SPEC clause) LatticeLib `word_class`
//
// The vector files are the reference. A port that disagrees with a vector is
// wrong, whichever port it is.

use eidetic_lib::segmenter::sentences;
use eidetic_lib::{classify_lattice_code, LatticeCodeGrammar, LatticeCodeState};
use lattice_lib::WordClass;
use std::collections::HashSet;
use serde::Deserialize;
use serde_json::{json, Value};

// The fixtures live at Tests/SharedVectors/ relative to the package root; this
// file is rust/tests/shared_vectors_test.rs, so the path walks up two
// directories (tests/ -> rust/ -> package root).
const GRAMMAR: &[u8] = include_bytes!("../../Tests/SharedVectors/grammar_vectors.json");
const SEGMENTER: &[u8] = include_bytes!("../../Tests/SharedVectors/segmenter_vectors.json");
const CODE_STATE: &[u8] = include_bytes!("../../Tests/SharedVectors/code_state_vectors.json");
const WORD_CLASS: &[u8] = include_bytes!("../../Tests/SharedVectors/word_class_vectors.json");

#[derive(Deserialize)]
struct VectorFile<V> {
    schema_version: String,
    vectors: Vec<V>,
}

/// Parses a vector file and checks its schema version is "1".
fn load<V: for<'de> Deserialize<'de>>(name: &str, bytes: &[u8]) -> Vec<V> {
    let file: VectorFile<V> =
        serde_json::from_slice(bytes).unwrap_or_else(|e| panic!("{name} must parse: {e}"));
    assert_eq!(file.schema_version, "1", "{name} must be schema_version 1");
    assert!(!file.vectors.is_empty(), "{name} must contain vectors");
    file.vectors
}

#[derive(Deserialize)]
struct GrammarVector {
    id: String,
    code: String,
    well_formed: bool,
}

#[derive(Deserialize)]
struct SegmenterVector {
    id: String,
    input: String,
    segments: Vec<String>,
}

#[derive(Deserialize)]
struct CodeStateVector {
    id: String,
    state: String,
    code: String,
    wire: Value,
}

// `path` is documentation only in the vector file, so it is not decoded.
#[derive(Deserialize)]
struct WordClassVector {
    id: String,
    input: String,
    expected: WordClass,
}

/// Every grammar vector gets the same verdict from EideticLib's
/// `LatticeCodeGrammar` and from LatticeLib's `is_well_formed`, and both equal
/// the vector. A mismatch between the two implementations fails here even when
/// one of them matches the vector.
#[test]
fn grammar_vectors_match_lattice_code_grammar_and_lattice_lib_code() {
    let mut failures = Vec::new();
    for v in load::<GrammarVector>("grammar_vectors.json", GRAMMAR) {
        let eidetic = LatticeCodeGrammar::is_well_formed(&v.code);
        let lattice = lattice_lib::is_well_formed(&v.code);
        if eidetic != v.well_formed || lattice != v.well_formed {
            failures.push(format!(
                "{}: code={:?} expected={} LatticeCodeGrammar={} lattice_lib={}",
                v.id, v.code, v.well_formed, eidetic, lattice
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "Grammar conformance FAILED:\n{}",
        failures.join("\n")
    );
}

/// `MAX_EXTENSION_DIGITS` is pinned to the same value in EideticLib and
/// LatticeLib (SPEC I-8).
#[test]
fn max_extension_digits_agree_with_lattice_lib() {
    assert_eq!(LatticeCodeGrammar::MAX_EXTENSION_DIGITS, 8);
    assert_eq!(
        LatticeCodeGrammar::MAX_EXTENSION_DIGITS,
        lattice_lib::MAX_EXTENSION_DIGITS
    );
}

/// Every segmenter vector splits to exactly the listed segments, and the
/// segments join back to the input (SPEC B-10, I-9, C-11).
#[test]
fn segmenter_vectors_match_delimiter_segmentation() {
    let mut failures = Vec::new();
    for v in load::<SegmenterVector>("segmenter_vectors.json", SEGMENTER) {
        let got = sentences(&v.input);
        if got != v.segments {
            failures.push(format!(
                "{}: input={:?} expected={:?} got={:?}",
                v.id, v.input, v.segments, got
            ));
        }
        if got.join("") != v.input {
            failures.push(format!("{}: segments do not join back to the input", v.id));
        }
    }
    assert!(
        failures.is_empty(),
        "Segmenter conformance FAILED:\n{}",
        failures.join("\n")
    );
}

/// Every code-state vector serializes to exactly its wire object and
/// deserializes from it back to the same state (SPEC I-11). Each vector's
/// code also classifies as SPEC B-5 says: a well-formed code gives the
/// vector's state against the set of `known` vector codes; a code that
/// fails the grammar gives `Malformed`. That lets a wire-only vector such as
/// `pending_unicode_raw` pin a raw payload classification would never produce.
#[test]
fn code_state_vectors_pin_the_wire_form() {
    let mut failures = Vec::new();
    let vectors = load::<CodeStateVector>("code_state_vectors.json", CODE_STATE);
    let known_codes: HashSet<String> = vectors
        .iter()
        .filter(|v| v.state == "known")
        .map(|v| v.code.clone())
        .collect();
    for v in vectors {
        let state = match v.state.as_str() {
            "malformed" => LatticeCodeState::Malformed(v.code.clone()),
            "known" => LatticeCodeState::Known(v.code.clone()),
            "pending" => LatticeCodeState::Pending(v.code.clone()),
            other => {
                failures.push(format!("{}: unknown state tag {other}", v.id));
                continue;
            }
        };
        let expected_class = if LatticeCodeGrammar::is_well_formed(&v.code) {
            state.clone()
        } else {
            LatticeCodeState::Malformed(v.code.clone())
        };
        let classified = classify_lattice_code(&v.code, &known_codes);
        if classified != expected_class {
            failures.push(format!(
                "{}: classified {classified:?} expected {expected_class:?}",
                v.id
            ));
        }
        let encoded = serde_json::to_value(&state).expect("state serializes");
        if encoded != v.wire {
            failures.push(format!("{}: encoded {encoded} expected {}", v.id, v.wire));
        }
        match serde_json::from_value::<LatticeCodeState>(v.wire.clone()) {
            Ok(decoded) if decoded == state => {}
            other => failures.push(format!("{}: wire decoded to {other:?}", v.id)),
        }
    }
    assert!(
        failures.is_empty(),
        "Wire-form conformance FAILED:\n{}",
        failures.join("\n")
    );
}

/// An unknown `state` tag is a decoding error, not a silent default.
#[test]
fn code_state_decoding_rejects_an_unknown_tag() {
    let wire = json!({"state": "resolved", "code": "540"});
    assert!(serde_json::from_value::<LatticeCodeState>(wire).is_err());
}

/// The word-class vector file is schema version 1 and carries at least one
/// vector.
#[test]
fn shared_vector_schema_is_one() {
    let file: VectorFile<WordClassVector> = serde_json::from_slice(WORD_CLASS)
        .unwrap_or_else(|e| panic!("word_class_vectors.json must parse: {e}"));
    assert_eq!(file.schema_version, "1");
    assert!(
        !file.vectors.is_empty(),
        "shared vectors file must carry at least one vector"
    );
}

/// Every word-class vector resolves to its expected `WordClass` through
/// LatticeLib's recording `word_class`, the form Swift's
/// `LatticeLib.wordClass(_:)` is. Recording submits nothing to the novel-token
/// pool unless `LATTICE_POOL_DIR` is set.
#[test]
fn all_shared_vectors_match() {
    let _guard = crate::serial::global_lock();
    let mut failures = Vec::new();
    for v in load::<WordClassVector>("word_class_vectors.json", WORD_CLASS) {
        let actual = lattice_lib::word_class(&v.input);
        if actual != v.expected {
            failures.push(format!("{}: expected {:?} got {:?}", v.id, v.expected, actual));
        }
    }
    assert!(
        failures.is_empty(),
        "Shared-vector conformance failures:\n{}",
        failures.join("\n")
    );
}
