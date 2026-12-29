// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::VectorSimilaritySignal;
use genius_locus_kit::SchedulerSignalRouteOutcome as SignalRouteOutcome;

use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};

use super::support::{fire_spec, make_storage, T0_MILLIS};

// MARK: - corpus-lane parity (mirrors Swift corpusLaneEmitsDrawerLevelAssociations)

/// Production shared-content estates key corpus vectors directly by Drawer
/// ID. This test proves the signal's corpus lane emits one Drawer-level
/// association for two semantically near Drawers without an identity remap.
#[test]
fn corpus_lane_emits_drawer_level_associations() {
    // Token-bag provider: sums a per-token deterministic vector so sentences
    // sharing most tokens land near each other in engram space — the
    // semantic property production's distributional ensemble provides (the
    // whole-text Deterministic hash does not).
    let provider = synapsekit::FloatSimHashEmbeddingProvider::new(
        "assoc-token-bag-v1",
        "1.0",
        0xC0FF_EE01,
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
    let corpus = Arc::new(
        CorpusContentEngine::standalone_on(
            make_storage(),
            vec![EmbeddingModelConfig::Pretrained { provider: Box::new(provider) }],
        )
        .expect("CorpusContentEngine::standalone_on"),
    );

    // Cross-drawer near pair (one shared token universe) …
    corpus
        .ingest("the api timeout is 30 seconds", "drawer-A", T0_MILLIS)
        .expect("ingest A");
    corpus
        .ingest("the api timeout is 90 seconds", "drawer-B", T0_MILLIS)
        .expect("ingest B");
    // … and a far drawer in a disjoint token universe.
    corpus
        .ingest("zebra quagga okapi giraffe pronghorn", "drawer-C", T0_MILLIS)
        .expect("ingest C");

    // "test-v1" matches no corpus row — the drawer-keyed lane is empty by
    // construction; only the corpus lane can find pairs.
    let spec = VectorSimilaritySignal::spec(
        corpus.shared_vector_store(),
        "test-v1".to_string(),
        VectorSimilaritySignal::DEFAULT_PROXIMITY_THRESHOLD,
        VectorSimilaritySignal::DEFAULT_PROBE_LIMIT,
        Some(Arc::clone(&corpus)),
        None, // index_state: None, nothing is tombstoned in this parity test
        None, // edge_checker: None for this parity test
    );
    let report = fire_spec(spec);

    let associate_count = report
        .recent_outcomes
        .iter()
        .filter(|o| {
            matches!(
                o,
                SignalRouteOutcome::Routed { verb }
                | SignalRouteOutcome::RoutedButVerbStubbed { verb }
                if verb == "associate"
            )
        })
        .count();
    assert_eq!(
        associate_count, 1,
        "exactly one drawer-level associate: the A/B pair emits, the same-drawer C pair collapses"
    );
    // 1 associate + 1 scan-summary diagnostic.
    assert_eq!(report.emission_count, 2);
    assert_eq!(report.recent_diagnostics.len(), 1);
}
