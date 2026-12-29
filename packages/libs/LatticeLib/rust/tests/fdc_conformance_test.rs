// codechi:test zit
// fdc_conformance_test.rs — FDC façade conformance and stemmer gate
//
// `fdc_conformance_all_vectors_match` checks the code from `Fdc::encode`
// and the code/Q-ID from `Fdc::encode_anchor_no_record`, plus `Fdc::ancestors`
// and `Fdc::label` results, against `fdc_conformance.json` for every vector.
// The baseline is the HMM path: novel
// tokens are classified via the integer-Viterbi HMM (`word_class::hmm_tag`),
// byte-identical across ports on every platform.
//
// HMM is the default novel-token path on ALL platforms. The Apple NLTagger path
// is opt-in only and is NOT exercised or treated as a baseline here. The
// production `Fdc::encode` / `Fdc::encode_anchor` path uses HMM everywhere, so
// this conformance gate covers the production path on all platforms.
//
// Conformance scope:
//   Rust-HMM scalar (self-consistent) + byte-identity with the cross-port HMM (all platforms).
//
// The four-way conformance matrix (Swift-scalar, Swift-Metal, Rust-scalar,
// Rust-BLAS/NEON) does NOT apply here: FDC is a pure string/bag computation
// with no vector/matrix dimension, so there is no Metal kernel and no BLAS/NEON
// leg.
//
// Seed: N/A (determinism comes from the pinned artifacts and the algorithm,
// not from a hash-family seed).

use lattice_lib::fdc_matcher::ScoreMode;
use lattice_lib::fdc_signatures::{FdcSignatureSources, FdcSignatures};
use lattice_lib::{CanonicalizationLexicon, Fdc, FdcEntry, FdcFrame, FdcMatcher};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Deserialize)]
struct ConformanceVector {
    input: String,
    code: Option<String>,
    concept_qid: Option<String>,
    ancestors: Vec<String>,
    label: Option<String>,
}

#[test]
fn fdc_conformance_all_vectors_match() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    // Load the fixture.
    let fixture_bytes = include_bytes!("fixtures/fdc_conformance.json");
    let vectors: Vec<ConformanceVector> =
        serde_json::from_slice(fixture_bytes).expect("conformance fixture must parse");

    assert!(!vectors.is_empty(), "fixture must not be empty");
    assert!(
        Fdc::is_available(),
        "Rust FDC runtime must have loaded all artifacts"
    );

    let total = vectors.len();
    let mut pass = 0usize;
    let mut failures: Vec<String> = Vec::new();

    for v in &vectors {
        let encoded_code = Fdc::encode(&v.input);
        let (rust_code, rust_qid) = Fdc::encode_anchor_no_record(&v.input);
        let rust_ancestors = rust_code.as_deref().map(Fdc::ancestors).unwrap_or_default();
        let rust_label = rust_code.as_deref().and_then(Fdc::label);
        let failures_before = failures.len();
        if encoded_code != v.code {
            failures.push(format!(
                "MISMATCH field=code(encode) input={:?} expected={:?} got={:?}",
                v.input, v.code, encoded_code
            ));
        }
        if rust_code != v.code {
            failures.push(format!(
                "MISMATCH field=code input={:?} expected={:?} got={:?}",
                v.input, v.code, rust_code
            ));
        }
        if rust_qid != v.concept_qid {
            failures.push(format!(
                "MISMATCH field=concept_qid input={:?} expected={:?} got={:?}",
                v.input, v.concept_qid, rust_qid
            ));
        }
        if rust_ancestors != v.ancestors {
            failures.push(format!(
                "MISMATCH field=ancestors input={:?} expected={:?} got={:?}",
                v.input, v.ancestors, rust_ancestors
            ));
        }
        if rust_label != v.label {
            failures.push(format!(
                "MISMATCH field=label input={:?} expected={:?} got={:?}",
                v.input, v.label, rust_label
            ));
        }
        if failures.len() == failures_before {
            pass += 1;
        }
    }

    if !failures.is_empty() {
        let report = failures.join("\n");
        panic!(
            "FDC conformance FAILED: {}/{} vectors pass\n{}",
            pass, total, report
        );
    }

    println!("FDC conformance: {}/{} vectors pass (100%)", pass, total);
}

#[test]
fn fdc_ancestors_facade_direct() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    // Ancestry follows the code shape, including codes absent from the frame.
    let cases: &[(&str, &[&str])] = &[
        ("547.7", &["000", "500", "540", "547"]),
        ("006.6", &["000", "006"]),
        ("000", &[]),
        ("", &[]),
        ("UNRESOLVED", &[]),
        ("999", &["000", "900", "990"]),
    ];
    for (code, expected) in cases {
        assert_eq!(Fdc::ancestors(code), *expected, "ancestors for {code:?}");
    }
}

#[test]
fn operational_fragments_use_generalities() {
    // Both inputs return from special classification before semantic fusion in
    // FdcMatcher::encode_anchor; Fdc::encode is a pure forward to matcher.encode.
    // This local hierarchy needs no semantic model, and these inputs never reach
    // the live table or shared cache, so no shared_lock is needed.
    let signatures = FdcSignatures {
        version: "test".to_owned(),
        sig_terms: HashMap::from([
            ("000".to_owned(), HashSet::from(["general".to_owned()])),
            ("005".to_owned(), HashSet::from(["program".to_owned()])),
        ]),
        source_terms: HashMap::from([
            (
                "000".to_owned(),
                FdcSignatureSources {
                    label: HashSet::from(["general".to_owned()]),
                    ..Default::default()
                },
            ),
            (
                "005".to_owned(),
                FdcSignatureSources {
                    label: HashSet::from(["program".to_owned()]),
                    ..Default::default()
                },
            ),
        ]),
    };
    let matcher = FdcMatcher::new_with_mode_hierarchy_and_semantic(
        CanonicalizationLexicon {
            version: "test".to_owned(),
            language: "en".to_owned(),
            entries: HashMap::new(),
        },
        FdcFrame {
            frame_version: "test".to_owned(),
            codes: vec![
                FdcEntry {
                    code: "000".to_owned(),
                    label: "Generalities".to_owned(),
                },
                FdcEntry {
                    code: "005".to_owned(),
                    label: "Programming".to_owned(),
                },
            ],
        },
        &signatures,
        1, // Match the runtime's raw-overlap stop threshold.
        ScoreMode::Idf,
        true,
        None,
    );
    let shell = r#"
git worktree prune
rm -f .git/index.lock
read_signal() {
  sqlite3 estate.sqlite 'select 1;'
}
"#;
    let markdown = r#"
# Monthly Canon Audit

```bash
set -euo pipefail
git status --short
```
"#;

    assert_eq!(matcher.encode(shell), Some("000".to_owned()));
    assert_eq!(matcher.encode_anchor(shell).1, None);
    assert_eq!(matcher.encode(markdown), Some("000".to_owned()));
    assert_eq!(matcher.encode_anchor(markdown).1, None);
}

#[test]
fn source_code_memories_use_programming_subject() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    let swift_source = r#"
et nodeId: String
public let indexType: IndexType
public var semanticVector: [Double]
public var graphVector: GraphVector
public var behavioralVector: BehavioralVector
public var temporalVector: TemporalVector
public let createdAt: Date
public var updatedAt: Date
"#;
    assert_eq!(Fdc::encode(swift_source), Some("005".to_owned()));
    assert_eq!(
        Fdc::encode_anchor(swift_source).1.as_deref(),
        Some("Q17118377")
    );
    assert_eq!(Fdc::CLASSIFIER_VERSION, "4.2.0");
    assert_ne!(
        Fdc::encode("Let us remember the meeting.\nLet everyone review the notes."),
        Some("005".to_owned())
    );
}

#[test]
fn incidental_inherited_signature_terms_do_not_certify_narrow_headings() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    // The compact signature artifact flattens label/title/article/ancestor terms
    // into one membership set. The runtime may use that broad set for recall, but
    // it must not return a narrow user-facing code unless the winning code's own
    // heading is supported by the query.
    assert_eq!(
        Fdc::encode("machine learning neural networks artificial intelligence"),
        Some("004".to_owned()),
        "machine-learning terms must classify as computer science, not acupuncture"
    );
    assert_eq!(
        Fdc::encode("web development HTML programming"),
        Some("005".to_owned()),
        "web-development terms must classify as programming, not Great Britain"
    );
    assert_eq!(
        Fdc::encode("distributed systems cloud computing"),
        Some("004".to_owned()),
        "distributed-systems terms must classify as computer science, not Southeast Asia"
    );
}

#[test]
fn partial_qualified_heading_matches_do_not_overdescend() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    assert_ne!(
        Fdc::encode("art painting sculpture museum"),
        Some("755".to_owned()),
        "generic art/painting text must not descend into religious painting without religious evidence"
    );
    assert_ne!(
        Fdc::encode("transportation automobile travel vehicles"),
        Some("699".to_owned()),
        "generic transportation text must not descend into railroad cars without railroad evidence"
    );
}

#[test]
fn own_heading_evidence_still_resolves_accessible_disability_topics() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    assert_eq!(
        Fdc::encode("People with disabilities Blind Deaf"),
        Some("362.4".to_owned())
    );
    assert_eq!(
        Fdc::encode("screen reader accessibility braille deaf blind disability"),
        Some("362.4".to_owned())
    );
}

#[test]
fn specific_own_heading_evidence_still_resolves_supported_topics() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    assert_eq!(
        Fdc::encode("computer graphics rendering visualization"),
        Some("006.6".to_owned())
    );
    assert_eq!(
        Fdc::encode("chemistry organic reactions molecules"),
        Some("547".to_owned())
    );
}

#[test]
fn query_repetition_cannot_manufacture_precision() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    assert_eq!(
        Fdc::encode("railroad chemistry"),
        Fdc::encode("railroad railroad railroad chemistry")
    );
    assert_ne!(Fdc::encode("blind chemistry"), Some("362.4".to_owned()));
}

#[test]
fn encode_uses_the_same_canonical_classifier_as_encode_anchor() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    // The tokenizer must split on ASCII colons: UAX #29 keeps them inside a word,
    // so the colon split is applied after segmentation.
    let text = "TASK:MXE-2026-0151-VERIFY|FILES:hydration.rs|PATTERNS:stale-inline-comment:CLOSED(v3+v3+v2=8)|TESTS:4/4-exit0|VERDICT:PASS";
    assert_eq!(Fdc::encode(text).as_deref(), Some("700"));
    assert_eq!(Fdc::encode(text), Fdc::encode_anchor(text).0);
}

#[test]
fn recalculation_version_covers_algorithm_and_artifacts() {
    // slow: end-to-end product validation (FDC build)
    let _guard = crate::serial::shared_lock();
    let version = Fdc::recalculation_version();
    assert!(version.contains("classifier:4.2.0"));
    assert!(version.contains("frame:1.1.0"));
    assert!(version.contains("lexicon:1.1.0"));
    assert!(version.contains("signatures:2.0.0"));
    assert!(version.contains("semantic:1.0.0:"));
    assert!(version.contains(Fdc::semantic_model_sha256()));
}

/// Stemmer conformance against SnowballEnglish.json. Both ports MUST produce
/// byte-identical stems for every input in that corpus.
#[test]
fn stemmer_conformance_snowball_corpus() {
    use lattice_lib::stemmer::stem;

    // Load the bundled reference corpus.
    const CORPUS_BYTES: &[u8] =
        include_bytes!("../../Sources/LatticeLib/Resources/SnowballEnglish.json");

    #[derive(Deserialize)]
    struct Corpus {
        pairs: Vec<Pair>,
    }

    #[derive(Deserialize)]
    struct Pair {
        input: String,
        expected_stem: String,
    }

    let corpus: Corpus =
        serde_json::from_slice(CORPUS_BYTES).expect("SnowballEnglish.json must parse");

    let total = corpus.pairs.len();
    let mut pass = 0usize;
    let mut failures: Vec<String> = Vec::new();

    for pair in &corpus.pairs {
        let got = stem(&pair.input);
        if got == pair.expected_stem {
            pass += 1;
        } else {
            failures.push(format!(
                "MISMATCH input={:?} expected={:?} got={:?}",
                pair.input, pair.expected_stem, got
            ));
        }
    }

    if !failures.is_empty() {
        let report = failures.join("\n");
        panic!(
            "Stemmer conformance FAILED: {}/{} vectors pass\n{}",
            pass, total, report
        );
    }

    println!(
        "Stemmer conformance: {}/{} vectors pass (100%)",
        pass, total
    );
}
