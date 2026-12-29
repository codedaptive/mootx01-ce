// codechi:test rit
//! The corpus lane of the contradiction search.
use super::*;
use super::support::*;

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn corpus_lane_finds_contradictions() {
    // Production corpus rows are keyed by Drawer ID under the corpus's own
    // model_id: the estate lifecycle registers the corpus's shared vector
    // store and the encode pipeline writes every row by Drawer ID. Reproduce
    // that wiring shape and prove the lane-2 BM25 corpus lane finds the
    // value-divergent drawer pair.
    let (mut coord, h) = open_one();
    // Token-bag provider: sums a per-token deterministic vector so
    // sentences sharing most tokens land near each other in engram space
    // — the semantic property production's distributional ensemble
    // provides (the whole-text Deterministic hash does not; it leaves
    // every distinct sentence ~128 bits apart).
    let provider = synapsekit::FloatSimHashEmbeddingProvider::new(
        "hunt-token-bag-v1",
        "1.0",
        0xC0FF_EE00,
        |text: &str| {
            let mut acc = vec![0.0f32; 32];
            for token in text
                .to_lowercase()
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|t| !t.is_empty())
            {
                let mut h = token.bytes().fold(14_695_981_039_346_656_037u64, |a, b| {
                    (a ^ u64::from(b)).wrapping_mul(1_099_511_628_211)
                });
                for slot in acc.iter_mut() {
                    h = h
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(1_442_695_040_888_963_407);
                    let mantissa = (h >> 40) as f32 / (1u64 << 24) as f32;
                    *slot += mantissa * 2.0 - 1.0;
                }
            }
            Ok(acc)
        },
    );
    let corpus = crate::test_support::attached_corpus(
        &coord,
        &h,
        coord.inventory_snapshot_storage(&h).expect("estate storage"),
        vec![EmbeddingModelConfig::Pretrained { provider: Box::new(provider) }],
    );
    coord.register_vector_store(&h, corpus.shared_vector_store());
    coord.register_corpus(&h, corpus.clone()).expect("register corpus");

    let a = coord
        .capture(&h, cap_frame("the api timeout is 30 seconds"), NOW)
        .expect("capture a");
    let b = coord
        .capture(&h, cap_frame("the api timeout is 90 seconds"), NOW)
        .expect("capture b");
    let filler = coord
        .capture(&h, cap_frame("grocery list apples and oranges"), NOW)
        .expect("capture filler");
    for drawer in [&a, &b, &filler] {
        corpus.index_content(&drawer.id, NOW).expect("index");
    }

    // Default model_id "minilm-v6" matches no corpus row — lane 1 is
    // empty by construction; only the corpus lane can find the pair.
    let report = coord
        .hunt_contradictions(&h, "minilm-v6", 50, None, 64, NOW)
        .expect("hunt");
    assert!(report.vector_store_available);
    assert_eq!(
        report.proposed.len(),
        1,
        "corpus lane must propose the value-divergent pair"
    );
    let p = &report.proposed[0];
    assert_eq!(p.cue_kind, "value_divergence");
    let got: std::collections::HashSet<&str> =
        [p.source_drawer_id.as_str(), p.target_drawer_id.as_str()]
            .into_iter()
            .collect();
    let want: std::collections::HashSet<&str> =
        [a.id.as_str(), b.id.as_str()].into_iter().collect();
    assert_eq!(got, want);
}
