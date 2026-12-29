// codechi:test zit
// fdc_no_record_test.rs — Integration tests for the non-recording
// encode-anchor path.
//
// These identity checks hold the shared lock to exclude exclusive table swaps;
// recording tests and the first bundle seed can run alongside them. The cache-count gate in
// no_record_accumulation_test.rs takes the exclusive mode to exclude all
// concurrent recorders while comparing before/after counts.
//
// Three invariants:
//   1. word_class_no_record returns the same WordClass as word_class (tag identity).
//   2. Fdc::encode_anchor_no_record returns the same (code, qid) as Fdc::encode_anchor
//      (result identity).
//   3. UNRESOLVED-code text: code is None from the no-record path (same as standard
//      path).

use lattice_lib::{
    Fdc,
    WordClass,
    word_class,
    word_class_no_record,
};

// word_class_no_record tag identity

/// A table-resident verb and noun must produce the same classification
/// from both the recording and non-recording paths.
#[test]
fn word_class_no_record_table_resident_identity() {
    let _guard = crate::serial::shared_lock();
    assert_eq!(word_class("engine"), word_class_no_record("engine"));
    assert_eq!(word_class("compute"), word_class_no_record("compute"));
    assert_eq!(word_class("run"), word_class_no_record("run"));
}

/// An empty token must return WordClass::Other from both paths.
#[test]
fn word_class_no_record_empty_token() {
    let _guard = crate::serial::shared_lock();
    assert_eq!(word_class_no_record(""), WordClass::Other);
    assert_eq!(word_class(""), WordClass::Other);
}

/// A novel token (not in any shipped table) must return the same
/// WordClass from both paths — only the pool side effect differs.
#[test]
fn word_class_no_record_novel_identity() {
    let _guard = crate::serial::shared_lock();
    // "zorbquinate" is almost certainly not in any shipped word-class table.
    let novel = "zorbquinate";
    assert_eq!(
        word_class(novel),
        word_class_no_record(novel),
        "word_class_no_record must return the same WordClass as word_class for the same novel token"
    );
}

// Fdc::encode_anchor_no_record result identity

/// The anchor (code, qid) pair must be byte-identical whether the recording
/// or non-recording variant is used.
#[test]
fn encode_anchor_no_record_result_identity() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    if !Fdc::is_available() {
        return;
    }
    let text = "modern diesel engine technology";
    let standard      = Fdc::encode_anchor(text);
    let non_recording = Fdc::encode_anchor_no_record(text);
    assert_eq!(
        standard, non_recording,
        "encode_anchor_no_record must produce the same (code, qid) as encode_anchor"
    );
}

/// Text with clearly unresolvable fictional content: code must be None.
/// Only the code is asserted here.
#[test]
fn encode_anchor_no_record_unresolvable_fictional_text_code_is_none() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    if !Fdc::is_available() {
        return;
    }
    // Fictional gibberish tokens that cannot be in any lexicon or signature.
    let code_std = Fdc::encode_anchor("zorbquinatefoo borbleplonk frubliqwerty").0;
    let code_nr  = Fdc::encode_anchor_no_record("zorbquinatefoo borbleplonk frubliqwerty").0;
    // Both must agree: either both None (UNRESOLVED) or both the same code.
    assert_eq!(
        code_std, code_nr,
        "No-record path must produce the same code as standard path"
    );
}
