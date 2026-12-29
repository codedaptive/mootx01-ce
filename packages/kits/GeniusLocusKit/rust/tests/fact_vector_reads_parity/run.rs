// Builds one fixture's estate (encoder row, drawers, facts and their int8
// rows) and runs the fixture's read, normalised to `Observed` rows.
// Past 150 lines: `run` is one function, moved whole.

use std::collections::HashMap;
use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::fact_vectors::FactProbe;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::encoder_model_store::{EncoderModelRow, EncoderModelStore, Pooling};
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::{KGFactExtractionMetadata, KGFactOrigin};
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::{SpanVectorInput, VectorStore};

use super::support::{Fixture, Observed, Row, NOW};

fn inputs(rows: &[Row], content_version: &str) -> Vec<SpanVectorInput> {
    rows.iter()
        .map(|r| SpanVectorInput {
            index: r.index,
            int8: r.int8.clone(),
            scale: r.scale,
            start_word: 0,
            end_word: 1,
            content_version: content_version.to_string(),
        })
        .collect()
}

fn sensitivity(raw: &str) -> AdjectiveSensitivity {
    match raw {
        "normal" => AdjectiveSensitivity::Normal,
        "elevated" => AdjectiveSensitivity::Elevated,
        "restricted" => AdjectiveSensitivity::Restricted,
        "secret" => AdjectiveSensitivity::Secret,
        other => panic!("unknown sensitivity {other}"),
    }
}

/// Build the fixture estate and run its read.
pub(super) fn run(fixture: &Fixture) -> Vec<Observed> {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let storage = store.storage().expect("InMemoryDrawerStore exposes its storage");
    let h: EstateHandle = coord.open(store, OwnerCredentials::new("owner-fact-vector-fixture"), 1, 10).expect("open");
    let vector_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    let vector_store = Arc::new(VectorStore::open(vector_storage).expect("VectorStore::open"));
    coord.register_vector_store(&h, Arc::clone(&vector_store));

    // The fixture model is the estate's one active encoder model. Activated
    // before anything is written, so its bit clears touch nothing.
    let registry = EncoderModelStore::new(storage);
    registry
        .upsert(&EncoderModelRow::new(
            fixture.model_id.clone(),
            fixture.model_version.clone(),
            fixture.dim,
            String::new(),
            String::new(),
            Pooling::Mean,
            "fixture".to_string(),
            60,
            2,
            8,
            256,
            false,
        ))
        .expect("upsert");
    registry.activate(&fixture.model_id).expect("activate");
    assert!(coord.registered_span_encoder(&h).is_none());

    let mut drawer_id_by_key: HashMap<String, String> = HashMap::new();
    for spec in &fixture.drawers {
        let mut frame = CaptureFrame::new(
            spec.content.as_str(),
            CaptureChannel::Typed,
            "fact-vector-fixture",
            LatticeAnchor::udc("000"),
            "fact-vector-fixture",
            "test-model-v1",
        );
        frame.sensitivity = sensitivity(&spec.sensitivity);
        let drawer = coord.capture(&h, frame, NOW).expect("capture");
        drawer_id_by_key.insert(spec.key.clone(), drawer.id.clone());
        if spec.span_indexed {
            coord.estate_for(&h).unwrap().set_span_indexed_at(&drawer.id, NOW).expect("set_span_indexed_at");
        }
        if !spec.rows.is_empty() {
            vector_store
                .write_span_vectors(
                    &drawer.id,
                    &fixture.model_id,
                    &fixture.model_version,
                    &inputs(&spec.rows, "fixture"),
                    NOW,
                )
                .expect("write drawer rows");
        }
    }
    let key_by_drawer_id: HashMap<String, String> =
        drawer_id_by_key.iter().map(|(k, v)| (v.clone(), k.clone())).collect();
    let key = |drawer_id: &str| -> String {
        if drawer_id.is_empty() {
            String::new()
        } else {
            key_by_drawer_id.get(drawer_id).cloned().unwrap_or_else(|| format!("?{drawer_id}"))
        }
    };

    for spec in &fixture.facts {
        let source = if spec.source_drawer.is_empty() {
            String::new()
        } else {
            drawer_id_by_key.get(&spec.source_drawer).cloned().expect("fact source drawer key")
        };
        let extraction = KGFactExtractionMetadata {
            search_projection: spec.search_projection.clone(),
            search_projection_version: if spec.search_projection.is_empty() {
                String::new()
            } else {
                "fixture".to_string()
            },
            operational_bitmap: 0,
            ..KGFactExtractionMetadata::default()
        };
        coord
            .add_kg_fact_with_id_origin_and_extraction(
                &h,
                &spec.id,
                &spec.subject,
                &spec.predicate,
                &spec.object,
                &source,
                &KGFactOrigin::default(),
                &extraction,
                NOW,
            )
            .expect("file fact");
        if spec.retired {
            coord.withdraw_kg_fact(&h, &spec.id, "fixture", None, NOW).expect("retire fact");
        }
        // Rows after any retirement, so a retired fact still HAS rows and
        // the read proves it ignores them.
        if !spec.rows.is_empty() {
            vector_store
                .write_span_vectors(&spec.id, &fixture.model_id, &fixture.model_version, &inputs(&spec.rows, &source), NOW)
                .expect("write fact rows");
        }
    }

    let probe = &fixture.probe;
    match fixture.read.as_str() {
        "facts_nearest" => coord
            .facts_nearest(&h, &FactProbe::Vector(probe.vector.clone().expect("vector probe")), fixture.limit)
            .expect("facts_nearest")
            .into_iter()
            .map(|m| Observed {
                id: m.fact_id,
                score: f64::from(m.score),
                half: Some(m.half.as_str().to_string()),
                span_index: None,
                source_drawer: key(&m.source_drawer_id),
            })
            .collect(),
        "facts_matching_text" => coord
            .facts_matching_text(&h, probe.text.as_deref().expect("text probe"), fixture.limit)
            .expect("facts_matching_text")
            .into_iter()
            .map(|m| Observed {
                id: m.fact_id,
                score: m.score,
                half: None,
                span_index: None,
                source_drawer: key(&m.source_drawer_id),
            })
            .collect(),
        "memories_for_fact" => coord
            .memories_for_fact_at(&h, probe.fact_id.as_deref().expect("fact probe"), fixture.limit, NOW)
            .expect("memories_for_fact_at")
            .into_iter()
            .map(|m| Observed {
                id: key(&m.drawer_id),
                score: f64::from(m.score),
                half: Some(m.half.as_str().to_string()),
                span_index: Some(m.span_index),
                source_drawer: String::new(),
            })
            .collect(),
        "facts_for_memory" => {
            let drawer_key = probe.drawer.as_deref().expect("drawer probe");
            let drawer_id = drawer_id_by_key.get(drawer_key).cloned().expect("probe drawer key");
            coord
                .facts_for_memory_at(&h, &drawer_id, fixture.limit, NOW)
                .expect("facts_for_memory_at")
                .into_iter()
                .map(|m| Observed {
                    id: m.fact_id,
                    score: f64::from(m.score),
                    half: Some(m.half.as_str().to_string()),
                    span_index: None,
                    source_drawer: key(&m.source_drawer_id),
                })
                .collect()
        }
        "facts_like_fact" => coord
            .facts_like_fact(&h, probe.fact_id.as_deref().expect("fact probe"), fixture.limit)
            .expect("facts_like_fact")
            .into_iter()
            .map(|m| Observed {
                id: m.fact_id,
                score: f64::from(m.score),
                half: Some(m.half.as_str().to_string()),
                span_index: None,
                source_drawer: key(&m.source_drawer_id),
            })
            .collect(),
        "memories_for_facts_parity" => {
            // Every fixture fact (retired and row-less ones included), one id
            // repeated and one unknown, so absence and dedup are covered too.
            let mut ids: Vec<&str> = fixture.facts.iter().map(|f| f.id.as_str()).collect();
            ids.push(fixture.facts[0].id.as_str());
            ids.push("fact-not-in-fixture");
            for limit in [fixture.limit, 1, 100] {
                let batch = coord.memories_for_facts_at(&h, &ids, limit, NOW).expect("memories_for_facts_at");
                for id in &ids {
                    let single = coord.memories_for_fact_at(&h, id, limit, NOW).expect("memories_for_fact_at");
                    assert_eq!(batch.get(*id).cloned().unwrap_or_default(), single, "fact {id} limit {limit}");
                    assert_eq!(batch.contains_key(*id), !single.is_empty(), "fact {id} limit {limit}: absent iff empty");
                }
                assert!(batch.keys().all(|k| ids.contains(&k.as_str())));
            }
            let probe_fact = probe.fact_id.as_deref().expect("fact probe");
            coord
                .memories_for_facts_at(&h, &ids, fixture.limit, NOW)
                .expect("memories_for_facts_at")
                .remove(probe_fact)
                .unwrap_or_default()
                .into_iter()
                .map(|m| Observed {
                    id: key(&m.drawer_id),
                    score: f64::from(m.score),
                    half: Some(m.half.as_str().to_string()),
                    span_index: Some(m.span_index),
                    source_drawer: String::new(),
                })
                .collect()
        }
        other => panic!("unknown read {other}"),
    }
}
