// codechi:test zut
use corpus_kit::{BM25Parameters, BM25Weighting, TermFreqTable, QUANT_SCALE};
use serde_json::{json, Value};
use std::collections::HashMap;

struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        let s = if seed == 0 { 0x9E3779B97F4A7C15 } else { seed };
        XorShift64 { state: s }
    }
    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
    fn next_in_range(&mut self, lo: i64, hi: i64) -> i64 {
        let span = (hi - lo + 1) as u64;
        lo + (self.next() % span) as i64
    }
}

const FIXTURE_NUM_DOCS: i64 = 240;
const FIXTURE_NUM_TERMS: i64 = 60;
const FIXTURE_SEED: u64 = 0xDB25_0001;
const FIXTURE_K1: f64 = 1.2;
const FIXTURE_B: f64 = 0.75;

fn build_fixture() -> (TermFreqTable, HashMap<String, usize>) {
    let mut rng = XorShift64::new(FIXTURE_SEED);

    let mut doc_lengths: HashMap<String, usize> = HashMap::new();
    let mut doc_ids: Vec<String> = Vec::with_capacity(FIXTURE_NUM_DOCS as usize);
    for d in 0..FIXTURE_NUM_DOCS {
        let id = format!("d{:03}", d);
        doc_ids.push(id.clone());
        doc_lengths.insert(id, rng.next_in_range(5, 400) as usize);
    }

    let mut term_freqs: TermFreqTable = HashMap::new();
    for t in 0..FIXTURE_NUM_TERMS {
        let term = format!("t{:03}", t);
        let df_target = rng.next_in_range(1, FIXTURE_NUM_DOCS);
        let mut doc_tfs: HashMap<String, usize> = HashMap::new();
        for d in 0..FIXTURE_NUM_DOCS {
            let roll = rng.next_in_range(1, FIXTURE_NUM_DOCS);
            if roll <= df_target {
                let tf = rng.next_in_range(1, 30) as usize;
                doc_tfs.insert(doc_ids[d as usize].clone(), tf);
            }
        }
        if doc_tfs.is_empty() {
            doc_tfs.insert(doc_ids[0].clone(), rng.next_in_range(1, 30) as usize);
        }
        term_freqs.insert(term, doc_tfs);
    }

    (term_freqs, doc_lengths)
}

fn generate_vectors(tf: &TermFreqTable, lengths: &HashMap<String, usize>, p: BM25Parameters) -> Value {
    let total: usize = lengths.values().sum();
    let avgdl = total as f64 / lengths.len() as f64;
    let mut terms = Vec::new();
    let mut vectors = Vec::new();
    let mut names: Vec<_> = tf.keys().collect();
    names.sort_unstable();
    for term in names {
        let docs = &tf[term];
        let idf = BM25Weighting::idf(lengths.len(), docs.len());
        let max_tf = u32::try_from(*docs.values().max().unwrap()).unwrap();
        let min_dl = u32::try_from(docs.keys().map(|id| lengths[id]).min().unwrap()).unwrap();
        terms.push(json!({
            "term": term, "df": docs.len(), "idf_bits": format!("0x{:016X}", idf.to_bits()),
            "max_tf": max_tf, "min_dl": min_dl,
            "bound": BM25Weighting::impact_bound(max_tf, min_dl, idf, avgdl, p),
        }));
        let mut items: Vec<_> = docs.keys().collect();
        items.sort_unstable();
        for item in items {
            let freq = u32::try_from(docs[item]).unwrap();
            let dl = u32::try_from(lengths[item]).unwrap();
            vectors.push(json!({
                "term": term, "item": item, "tf": freq, "dl": dl,
                "impact": BM25Weighting::impact(freq, dl, idf, avgdl, p),
            }));
        }
    }
    json!({
        "schema_version": "2", "seed": format!("0x{FIXTURE_SEED:016X}"), "k1": p.k1, "b": p.b,
        "quant_scale": QUANT_SCALE, "num_docs": lengths.len(), "num_terms": tf.len(),
        "total_length": total, "avgdl_bits": format!("0x{:016X}", avgdl.to_bits()),
        "terms": terms, "vectors": vectors,
    })
}

#[test]
fn rust_production_matches_canonical() {
    let expected: Value = serde_json::from_slice(include_bytes!(
        "../../Tests/SharedVectors/bm25_impact_vectors.json"
    )).unwrap();
    assert_eq!(expected["schema_version"], "2");
    let (tf, lengths) = build_fixture();
    let p = BM25Parameters::new(FIXTURE_K1, FIXTURE_B);
    let actual = generate_vectors(&tf, &lengths, p);
    for key in ["seed", "k1", "b", "quant_scale", "num_docs", "num_terms", "total_length", "avgdl_bits"] {
        assert_eq!(actual[key], expected[key], "{key}");
    }
    for key in ["terms", "vectors"] {
        let rows = actual[key].as_array().unwrap();
        assert_eq!(rows.len(), expected[key].as_array().unwrap().len());
        for (i, row) in rows.iter().enumerate() {
            assert_eq!(row, &expected[key][i], "{key}[{i}]");
        }
    }
    let (index, mapping) = BM25Weighting::build(&tf, &lengths, p);
    let mut impacts = HashMap::new();
    for (term, id) in &mapping {
        for hit in index.exhaustive_scan(&[(*id, QUANT_SCALE)], lengths.len()) {
            impacts.insert((term.as_str(), hit.item_id), hit.impact);
        }
    }
    let vectors = expected["vectors"].as_array().unwrap();
    assert_eq!(impacts.len(), vectors.len());
    for row in vectors {
        let key = (row["term"].as_str().unwrap(), row["item"].as_str().unwrap().to_owned());
        assert_eq!(impacts[&key], row["impact"].as_i64().unwrap() as f32, "{key:?}");
    }
}
