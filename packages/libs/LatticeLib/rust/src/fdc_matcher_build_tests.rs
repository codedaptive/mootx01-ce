// codechi:test zit
// fdc_matcher_build_tests.rs — construction tests for FdcMatcher (test-only)
//
// Registered from fdc_matcher.rs under #[cfg(test)]. It is a child module of
// fdc_matcher, so it reads the matcher's private internals; the phase functions
// are `pub(super)`, no wider than fdc_matcher.
//
// - The reference copy is test-only. Production code never calls it.
// - The equivalence tests assert that the production phases build the same
//   internals as the reference copy, bit for bit.
// - The bench is gated on FDC_BUILD_BENCH=1, so a normal test run skips it.

use super::*;
use crate::fdc_frame::FdcFrame;
use crate::fdc_runtime::{
    FRAME_JSON, LEXICON_JSON, SEMANTIC_METADATA_JSON, SEMANTIC_MODEL, SIGS_JSON, STOP_THRESHOLD,
    TABLE_JSON,
};
use crate::fdc_semantic_ranker::FdcSemanticRanker;
use crate::word_class_table::WordClassTable;
use std::fmt::Debug;
use std::hash::Hash;
use std::time::Instant;

/// Internals the construction must produce.
struct ReferenceInternals {
    term_to_id: HashMap<String, usize>,
    sig_term_ids: HashMap<String, Vec<usize>>,
    index_by_id: Vec<Vec<String>>,
    idf_by_id: Vec<f64>,
    sig_norm: HashMap<String, f64>,
    sig_idf_norm: HashMap<String, f64>,
    source_term_ids: HashMap<String, SourceTermIds>,
    own_idf_by_id: Vec<f64>,
}

/// TEST-ONLY single-function statement of the construction (M1..M6). Independent
/// oracle; do not edit it to follow production.
fn reference_build(signatures: &FdcSignatures) -> ReferenceInternals {
    let sig_terms_orig = &signatures.sig_terms;

    // 1. Collect every unique term across all signatures, sort alphabetically
    //    (BTreeSet), assign dense usize ids. Ascending String order → usize
    //    sort == String sort.
    let mut all_terms_set: std::collections::BTreeSet<String> =
        std::collections::BTreeSet::new();
    for terms in sig_terms_orig.values() {
        for t in terms {
            all_terms_set.insert(t.clone());
        }
    }
    let term_count = all_terms_set.len();
    // all_terms_set is a BTreeSet, so enumerate() assigns ids in ascending String order.
    let mut term_to_id: HashMap<String, usize> = HashMap::with_capacity(term_count);
    for (id, term) in all_terms_set.into_iter().enumerate() {
        term_to_id.insert(term, id);
    }

    // 2. Rebuild sig_term_ids: code → sorted Vec<TermID>.
    //    The Vec is sorted in ascending TermID order (== ascending String order)
    //    so the overlap in score() needs no additional sort.
    let mut sig_term_ids: HashMap<String, Vec<usize>> =
        HashMap::with_capacity(sig_terms_orig.len());
    for (code, terms) in sig_terms_orig {
        let mut ids: Vec<usize> = terms
            .iter()
            .filter_map(|t| term_to_id.get(t.as_str()).copied())
            .collect();
        ids.sort_unstable();
        sig_term_ids.insert(code.clone(), ids);
    }

    // 3. Build index_by_id: dense Vec<Vec<String>> indexed by TermID.
    let mut index_by_id: Vec<Vec<String>> = vec![Vec::new(); term_count];
    for (code, ids) in &sig_term_ids {
        for &id in ids {
            index_by_id[id].push(code.clone());
        }
    }
    // Sorted: index_by_id was filled while iterating a HashMap, whose order is not deterministic.
    for codes in &mut index_by_id {
        codes.sort();
    }

    // df[id] = # signatures containing the term with that id;
    // idf[id] = ln(N / df[id]). A term in every signature carries idf 0.
    let n = sig_terms_orig.len() as f64;
    let mut df: Vec<usize> = vec![0usize; term_count];
    for (code, _) in sig_terms_orig {
        if let Some(ids) = sig_term_ids.get(code) {
            for &id in ids {
                df[id] += 1;
            }
        }
    }
    let mut idf_by_id: Vec<f64> = vec![0.0f64; term_count];
    for id in 0..term_count {
        if df[id] > 0 {
            idf_by_id[id] = (n / df[id] as f64).ln();
        }
    }

    // 5. Per-signature norms.
    //    sig_norm[code]     = sqrt(|sig|)
    //    sig_idf_norm[code] = sqrt(Σ idf(t)²), summed in ascending TermID order.
    let mut sig_norm: HashMap<String, f64> = HashMap::with_capacity(sig_terms_orig.len());
    let mut sig_idf_norm: HashMap<String, f64> = HashMap::with_capacity(sig_terms_orig.len());
    for (code, ids) in &sig_term_ids {
        sig_norm.insert(
            code.clone(),
            if ids.is_empty() {
                0.0
            } else {
                (ids.len() as f64).sqrt()
            },
        );
        let mut ss = 0.0f64;
        for &id in ids {
            let w = idf_by_id[id];
            ss += w * w;
        }
        sig_idf_norm.insert(code.clone(), if ss > 0.0 { ss.sqrt() } else { 0.0 });
    }

    // 6. Source-owned evidence and its own idf.
    let mut source_term_ids: HashMap<String, SourceTermIds> =
        HashMap::with_capacity(signatures.source_terms.len());
    let mut own_df: Vec<usize> = vec![0; term_count];
    for (code, sources) in &signatures.source_terms {
        let encode = |terms: &std::collections::HashSet<String>| {
            let mut ids: Vec<usize> = terms
                .iter()
                .filter_map(|term| term_to_id.get(term.as_str()).copied())
                .collect();
            ids.sort_unstable();
            ids.dedup();
            ids
        };
        let encoded = SourceTermIds {
            label: encode(&sources.label),
            alias: encode(&sources.alias),
            title: encode(&sources.title),
            article: encode(&sources.article),
        };
        let mut all: Vec<usize> = encoded
            .label
            .iter()
            .chain(encoded.alias.iter())
            .chain(encoded.title.iter())
            .chain(encoded.article.iter())
            .copied()
            .collect();
        all.sort_unstable();
        all.dedup();
        for id in all {
            own_df[id] += 1;
        }
        source_term_ids.insert(code.clone(), encoded);
    }
    let own_n = source_term_ids.len().max(1) as f64;
    let mut own_idf_by_id = vec![0.0f64; term_count];
    for (id, count) in own_df.into_iter().enumerate() {
        if count > 0 {
            own_idf_by_id[id] = (own_n / count as f64).ln();
        }
    }

    ReferenceInternals {
        term_to_id,
        sig_term_ids,
        index_by_id,
        idf_by_id,
        sig_norm,
        sig_idf_norm,
        source_term_ids,
        own_idf_by_id,
    }
}

/// First key whose value differs between two maps, or None when they match.
/// Keys are visited in sorted order so the report is stable.
fn map_diff<K, V>(name: &str, a: &HashMap<K, V>, b: &HashMap<K, V>) -> Option<String>
where
    K: Eq + Hash + Ord + Debug,
    V: PartialEq + Debug,
{
    if a.len() != b.len() {
        return Some(format!("{name}: {} entries vs {}", a.len(), b.len()));
    }
    let mut keys: Vec<&K> = a.keys().collect();
    keys.sort();
    for key in keys {
        match (a.get(key), b.get(key)) {
            (Some(x), Some(y)) if x == y => {}
            (x, y) => return Some(format!("{name}: key {key:?}: {x:?} vs {y:?}")),
        }
    }
    None
}

/// First index whose element differs between two slices, or None when equal.
fn vec_diff<V: PartialEq + Debug>(name: &str, a: &[V], b: &[V]) -> Option<String> {
    if a.len() != b.len() {
        return Some(format!("{name}: length {} vs {}", a.len(), b.len()));
    }
    a.iter()
        .zip(b.iter())
        .position(|(x, y)| x != y)
        .map(|i| format!("{name}: index {i}: {:?} vs {:?}", a[i], b[i]))
}

/// f64 values as their bit patterns, so equality means bit-exact.
fn bits(values: &[f64]) -> Vec<u64> {
    values.iter().map(|v| v.to_bits()).collect()
}

fn bits_map(map: &HashMap<String, f64>) -> HashMap<String, u64> {
    map.iter().map(|(k, v)| (k.clone(), v.to_bits())).collect()
}

fn source_view(map: &HashMap<String, SourceTermIds>) -> HashMap<String, [Vec<usize>; 4]> {
    map.iter()
        .map(|(k, v)| {
            (
                k.clone(),
                [v.label.clone(), v.alias.clone(), v.title.clone(), v.article.clone()],
            )
        })
        .collect()
}

/// Every difference between the reference internals and the matcher's internals.
/// An empty result means the construction matches bit for bit.
fn differences(reference: &ReferenceInternals, m: &FdcMatcher) -> Vec<String> {
    let mut diffs = Vec::new();
    diffs.extend(map_diff("term_to_id", &reference.term_to_id, &m.term_to_id));
    diffs.extend(map_diff("sig_term_ids", &reference.sig_term_ids, &m.sig_term_ids));
    // Map each CodeIndex back to its name, so the production lists compare against
    // the reference's string lists in the same order.
    let production_index: Vec<Vec<String>> = m
        .index_by_id
        .iter()
        .map(|indices| indices.iter().map(|&i| m.code_names[i].clone()).collect())
        .collect();
    diffs.extend(vec_diff("index_by_id", &reference.index_by_id, &production_index));
    if !m.code_names.windows(2).all(|pair| pair[0] < pair[1]) {
        diffs.push("code_names: not strictly ascending".to_owned());
    }
    diffs.extend(vec_diff("idf_by_id", &bits(&reference.idf_by_id), &bits(&m.idf_by_id)));
    diffs.extend(map_diff(
        "sig_norm",
        &bits_map(&reference.sig_norm),
        &bits_map(&m.sig_norm),
    ));
    diffs.extend(map_diff(
        "sig_idf_norm",
        &bits_map(&reference.sig_idf_norm),
        &bits_map(&m.sig_idf_norm),
    ));
    diffs.extend(map_diff(
        "source_term_ids",
        &source_view(&reference.source_term_ids),
        &source_view(&m.source_term_ids),
    ));
    diffs.extend(vec_diff(
        "own_idf_by_id",
        &bits(&reference.own_idf_by_id),
        &bits(&m.own_idf_by_id),
    ));
    diffs
}

fn set(items: &[&str]) -> HashSet<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// The production constructor on the bundled artifacts must build exactly the
/// reference internals.
#[test]
fn production_build_matches_reference_on_bundle() {
    // slow: end-to-end product validation (FDC build)
    let lexicon =
        CanonicalizationLexicon::from_json(LEXICON_JSON).expect("bundled lexicon decodes");
    let frame = FdcFrame::from_json(FRAME_JSON).expect("bundled frame decodes");
    let signatures = FdcSignatures::from_json(SIGS_JSON).expect("bundled signatures decode");

    let reference = reference_build(&signatures);
    assert!(!reference.term_to_id.is_empty(), "bundle produced no terms");

    let matcher = FdcMatcher::new_with_mode_hierarchy_and_semantic(
        lexicon,
        frame,
        &signatures,
        STOP_THRESHOLD,
        ScoreMode::Idf,
        true,
        None,
    );
    let diffs = differences(&reference, &matcher);
    assert!(
        diffs.is_empty(),
        "production build diverges from the reference:\n{}",
        diffs.join("\n")
    );
}

/// Hand-built edge cases the bundle does not exercise: a term carried by some
/// signatures but not all, an empty signature, a source term absent from every
/// recall set (dropped by the interning filter), a code that has only source
/// evidence, and a term repeated across source sets (counted once per code).
#[test]
fn production_build_matches_reference_on_edge_cases() {
    let lexicon =
        CanonicalizationLexicon::from_json(LEXICON_JSON).expect("bundled lexicon decodes");
    let frame = FdcFrame::from_json(FRAME_JSON).expect("bundled frame decodes");

    let mut sig_terms: HashMap<String, HashSet<String>> = HashMap::new();
    sig_terms.insert("100".to_owned(), set(&["alpha", "beta", "shared"]));
    sig_terms.insert("100.1".to_owned(), set(&["beta", "gamma", "shared"]));
    sig_terms.insert("200".to_owned(), set(&["shared"]));
    sig_terms.insert("300".to_owned(), HashSet::new());

    let mut source_terms: HashMap<String, FdcSignatureSources> = HashMap::new();
    source_terms.insert(
        "100".to_owned(),
        FdcSignatureSources {
            label: set(&["alpha"]),
            alias: set(&["beta", "not-in-any-recall-set"]),
            title: HashSet::new(),
            article: set(&["alpha"]),
        },
    );
    source_terms.insert(
        "100.1".to_owned(),
        FdcSignatureSources {
            label: set(&["gamma"]),
            ..Default::default()
        },
    );
    source_terms.insert(
        "300".to_owned(),
        FdcSignatureSources {
            title: set(&["shared"]),
            ..Default::default()
        },
    );
    source_terms.insert(
        "400".to_owned(),
        FdcSignatureSources {
            alias: set(&["gamma"]),
            ..Default::default()
        },
    );

    let signatures = FdcSignatures {
        version: "edge-cases".to_owned(),
        sig_terms,
        source_terms,
    };
    let reference = reference_build(&signatures);
    let matcher = FdcMatcher::new_with_mode_hierarchy_and_semantic(
        lexicon,
        frame,
        &signatures,
        STOP_THRESHOLD,
        ScoreMode::Idf,
        true,
        None,
    );
    let diffs = differences(&reference, &matcher);
    assert!(
        diffs.is_empty(),
        "production build diverges from the reference on edge cases:\n{}",
        diffs.join("\n")
    );
}

/// Builds the matcher from the shared parity fixture and checks the interned ids,
/// source term ids and own idf bits against it. The Swift port asserts the same
/// fixture. Every fixture term is NFC: Rust orders and compares terms by bytes,
/// while Swift String equality is canonical-equivalence based.
#[test]
fn fdc_matcher_build_matches_shared_parity_fixture() {
    // Shape of tests/fixtures/fdc_matcher_build_parity.json. The fixture's
    // "description" key is not listed, so serde ignores it.
    #[derive(serde::Deserialize)]
    struct Sources {
        label: Vec<String>,
        alias: Vec<String>,
        title: Vec<String>,
        article: Vec<String>,
    }
    #[derive(serde::Deserialize)]
    struct ExpectedIds {
        label: Vec<usize>,
        alias: Vec<usize>,
        title: Vec<usize>,
        article: Vec<usize>,
    }
    #[derive(serde::Deserialize)]
    struct Expected {
        term_to_id: HashMap<String, usize>,
        source_term_ids: HashMap<String, ExpectedIds>,
        own_n: usize,
        own_df: HashMap<String, usize>,
        dropped_source_only_terms: Vec<String>,
    }
    #[derive(serde::Deserialize)]
    struct Fixture {
        signatures: HashMap<String, Vec<String>>,
        source_signatures: HashMap<String, Sources>,
        expected: Expected,
    }

    let fixture: Fixture = serde_json::from_slice(include_bytes!(
        "../tests/fixtures/fdc_matcher_build_parity.json"
    ))
    .expect("parity fixture decodes");
    let expected = &fixture.expected;

    let sig_terms: HashMap<String, HashSet<String>> = fixture
        .signatures
        .iter()
        .map(|(code, terms)| (code.clone(), terms.iter().cloned().collect()))
        .collect();
    let source_terms: HashMap<String, FdcSignatureSources> = fixture
        .source_signatures
        .iter()
        .map(|(code, s)| {
            (
                code.clone(),
                FdcSignatureSources {
                    label: s.label.iter().cloned().collect(),
                    alias: s.alias.iter().cloned().collect(),
                    title: s.title.iter().cloned().collect(),
                    article: s.article.iter().cloned().collect(),
                },
            )
        })
        .collect();
    let signatures = FdcSignatures {
        version: "build-parity-fixture".to_owned(),
        sig_terms,
        source_terms,
    };

    let lexicon =
        CanonicalizationLexicon::from_json(LEXICON_JSON).expect("bundled lexicon decodes");
    let frame = FdcFrame::from_json(FRAME_JSON).expect("bundled frame decodes");
    let matcher = FdcMatcher::new_with_mode_hierarchy_and_semantic(
        lexicon,
        frame,
        &signatures,
        STOP_THRESHOLD,
        ScoreMode::Idf,
        true,
        None,
    );

    // Interning: the ids match the fixture, and a source-only term has no id.
    assert_eq!(matcher.term_to_id, expected.term_to_id, "term_to_id");
    for term in &expected.dropped_source_only_terms {
        assert!(
            !matcher.term_to_id.contains_key(term),
            "source-only term {term:?} must have no id"
        );
    }

    // Source term ids, per code and per list. The code set is exactly the fixture's.
    assert_eq!(
        matcher.source_term_ids.len(),
        expected.source_term_ids.len(),
        "source_term_ids code count"
    );
    for (code, want) in &expected.source_term_ids {
        let got = matcher
            .source_term_ids
            .get(code)
            .unwrap_or_else(|| panic!("code {code:?} missing from source_term_ids"));
        assert_eq!(got.label, want.label, "code {code:?} label ids");
        assert_eq!(got.alias, want.alias, "code {code:?} alias ids");
        assert_eq!(got.title, want.title, "code {code:?} title ids");
        assert_eq!(got.article, want.article, "code {code:?} article ids");
    }

    // Own idf: dense over term ids. A term in own_df holds ln(own_n / df), compared
    // by bit pattern. A term absent from own_df has no own idf, so its slot is 0.0.
    assert_eq!(
        matcher.own_idf_by_id.len(),
        matcher.term_to_id.len(),
        "own_idf_by_id is dense over term ids"
    );
    for term in expected.own_df.keys() {
        assert!(
            matcher.term_to_id.contains_key(term),
            "own_df term {term:?} has an id"
        );
    }
    let own_n = expected.own_n as f64;
    for (term, &id) in &matcher.term_to_id {
        match expected.own_df.get(term) {
            Some(&df) => {
                let want = (own_n / df as f64).ln();
                assert_eq!(
                    matcher.own_idf_by_id[id].to_bits(),
                    want.to_bits(),
                    "own idf bits for {term:?}"
                );
            }
            None => assert_eq!(
                matcher.own_idf_by_id[id], 0.0,
                "own idf for {term:?}, which is absent from own_df"
            ),
        }
    }
}

/// Runs `f`, records its wall time in milliseconds under `name`, and returns its
/// result. The result goes through black_box so the optimizer cannot drop the
/// work being timed.
fn timed<T>(rec: &mut Vec<(&'static str, f64)>, name: &'static str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let out = std::hint::black_box(f());
    rec.push((name, start.elapsed().as_secs_f64() * 1000.0));
    out
}

fn median(values: &[f64]) -> f64 {
    let mut v = values.to_vec();
    v.sort_by(|a, b| a.partial_cmp(b).expect("finite timings"));
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

fn min_of(values: &[f64]) -> f64 {
    values.iter().cloned().fold(f64::INFINITY, f64::min)
}

fn max_of(values: &[f64]) -> f64 {
    values.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
}

/// Gated bench: runs only when FDC_BUILD_BENCH=1. Five repetitions of the full
/// init sequence, each phase timed on its own. Prints the median, min and max per
/// phase. There is no warm-up: repetition 1 is the first-touch run, which is the
/// first-load cost this bench is for.
///
/// "total init" is the sum of the phase timings in one repetition, median over
/// repetitions. The cross-check line is the production constructor run end to end
/// on the same inputs. It is not part of the total, so M1..M6 are not counted twice.
#[test]
fn fdc_build_bench() {
    if std::env::var("FDC_BUILD_BENCH").ok().as_deref() != Some("1") {
        return;
    }
    const REPS: usize = 5;
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    // Each entry is a phase name with its samples across repetitions. Phases are
    // recorded in the same order every repetition.
    let mut samples: Vec<(&'static str, Vec<f64>)> = Vec::new();
    let mut totals: Vec<f64> = Vec::new();
    let mut cross_check: Vec<f64> = Vec::new();

    for _ in 0..REPS {
        let mut rec: Vec<(&'static str, f64)> = Vec::new();

        let lexicon = timed(&mut rec, "P0 lexicon decode", || {
            CanonicalizationLexicon::from_json(LEXICON_JSON).expect("lexicon decodes")
        });
        let frame = timed(&mut rec, "P0 frame decode", || {
            FdcFrame::from_json(FRAME_JSON).expect("frame decodes")
        });
        let file = timed(&mut rec, "P0 signatures decode", || {
            FdcSignatures::decode(SIGS_JSON).expect("signatures decode")
        });
        let signatures = timed(&mut rec, "P1 signatures flatten", || {
            FdcSignatures::flatten(file)
        });
        let ranker = timed(&mut rec, "semantic ranker", || {
            FdcSemanticRanker::from_artifacts(SEMANTIC_METADATA_JSON, SEMANTIC_MODEL)
                .expect("semantic ranker loads")
        });
        timed(&mut rec, "WordClassTable parse", || {
            serde_json::from_slice::<WordClassTable>(TABLE_JSON).expect("table parses")
        });
        timed(&mut rec, "frame clone", || frame.clone());

        let term_to_id = timed(&mut rec, "M1 intern", || intern_terms(&signatures.sig_terms));
        let term_count = term_to_id.len();
        let sig_term_ids = timed(&mut rec, "M2 sig_term_ids", || {
            build_sig_term_ids(&signatures.sig_terms, &term_to_id)
        });
        timed(&mut rec, "M3 index_by_id", || {
            build_index_by_id(&sig_term_ids, term_count)
        });
        let idf_by_id = timed(&mut rec, "M4 idf", || {
            build_idf_by_id(&sig_term_ids, term_count)
        });
        timed(&mut rec, "M5 norms", || build_norms(&sig_term_ids, &idf_by_id));
        timed(&mut rec, "M6 source_term_ids + own_idf", || {
            build_source_term_ids(&signatures.source_terms, &term_to_id, term_count)
        });

        // Cross-check: the production constructor on the same inputs, timed outside
        // the phase total.
        let start = Instant::now();
        let matcher = FdcMatcher::new_with_mode_hierarchy_and_semantic(
            lexicon,
            frame,
            &signatures,
            STOP_THRESHOLD,
            ScoreMode::Idf,
            true,
            Some(Arc::new(ranker)),
        );
        cross_check.push(start.elapsed().as_secs_f64() * 1000.0);
        std::hint::black_box(&matcher);

        totals.push(rec.iter().map(|(_, ms)| *ms).sum());
        for (i, (name, ms)) in rec.iter().enumerate() {
            if i == samples.len() {
                samples.push((name, Vec::new()));
            }
            samples[i].1.push(*ms);
        }
    }

    println!(
        "FDC_BUILD_BENCH profile={profile} reps={REPS} (ms; median, min, max; rep 1 is first-touch, no warm-up)"
    );
    println!("{:<34} {:>10} {:>10} {:>10}", "phase", "median", "min", "max");
    for (name, values) in &samples {
        println!(
            "{:<34} {:>10.3} {:>10.3} {:>10.3}",
            name,
            median(values),
            min_of(values),
            max_of(values)
        );
    }
    println!(
        "{:<34} {:>10.3} {:>10.3} {:>10.3}",
        "total init (sum of phases)",
        median(&totals),
        min_of(&totals),
        max_of(&totals)
    );
    println!(
        "{:<34} {:>10.3} {:>10.3} {:>10.3}",
        "matcher ctor end-to-end (xcheck)",
        median(&cross_check),
        min_of(&cross_check),
        max_of(&cross_check)
    );
}
