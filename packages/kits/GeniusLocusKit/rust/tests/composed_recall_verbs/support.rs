//! The fixture estate: open, seed, and the tunnel-kind and direction
//! decoders the verb cases use.
//! Past 150 lines: `seed` is one 144-line function that writes the whole fixture estate, moved
//! whole.

use std::sync::Arc;

use crate::attached_corpus::{attached_corpus, register_attached};
use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::span_rerank::{SpanRerankEncoding, SpanRerankError, SynapseSpanVectorReader};
use locus_kit::adjectives::{AdjectiveSensitivity, State};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::encoder_model_store::{EncoderModelRow, EncoderModelStore, Pooling};
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::{KGFactExtractionMetadata, KGFactOrigin};
use locus_kit::tunnel::{Tunnel, TunnelReadDirection};
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, Storage};
use substrate_lib::row_state::RowVerb;
use synapsekit::{SpanVectorInput, VectorStore};

use super::fixture::{load, Fixture, Row, TunnelSpec};

fn kind(name: &str) -> TunnelKind {
    match name {
        "parent" => TunnelKind::Parent,
        "respondsTo" => TunnelKind::RespondsTo,
        "supersedes" => TunnelKind::Supersedes,
        "references" => TunnelKind::References,
        other => panic!("unknown tunnel kind {other}"),
    }
}

pub(super) fn kinds(raw: &[i64]) -> Vec<TunnelKind> {
    raw.iter().map(|&r| TunnelKind::from_raw(r)).collect()
}

pub(super) fn direction(name: &str) -> TunnelReadDirection {
    match name {
        "outgoing" => TunnelReadDirection::Outgoing,
        "incoming" => TunnelReadDirection::Incoming,
        "both" => TunnelReadDirection::Both,
        other => panic!("unknown direction {other}"),
    }
}

fn span_inputs(rows: &[Row], content_version: &str) -> Vec<SpanVectorInput> {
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

/// A query encoder that returns one fixed vector: the span score reads rows,
/// never a model.
struct FixedQueryEncoder {
    model_id: String,
    vector: Vec<f32>,
}

impl SpanRerankEncoding for FixedQueryEncoder {
    fn model_id(&self) -> &str {
        &self.model_id
    }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, SpanRerankError> {
        Ok(self.vector.clone())
    }
}

pub(super) struct Seeded {
    pub(super) coord: EstateCoordinator,
    pub(super) handle: EstateHandle,
    pub(super) fixture: Fixture,
}

fn memory_storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)))
}

pub(super) fn open(now: i64) -> (EstateCoordinator, EstateHandle, Arc<dyn DrawerStore>) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(now, None).unwrap());
    let h = coord.open(Arc::clone(&store), OwnerCredentials::new("composed-recall-fixture"), 0, 100).expect("open");
    (coord, h, store)
}

/// Build the fixture estate. `with_corpus` and `with_span` register the BM25
/// and span sources; without them the columns are absent.
pub(super) fn seed(with_corpus: bool, with_span: bool) -> Seeded {
    let fixture = load();
    let now = fixture.time(0);
    let (mut coord, h, store) = open(now);
    let storage = store.storage().expect("InMemoryDrawerStore exposes its storage");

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
    let vectors = Arc::new(VectorStore::open(memory_storage()).expect("VectorStore::open"));
    coord.register_vector_store(&h, Arc::clone(&vectors));

    for spec in &fixture.drawers {
        let mut frame = CaptureFrame::new(
            spec.content.as_str(),
            CaptureChannel::Typed,
            spec.room.as_str(),
            LatticeAnchor::udc("000"),
            "composed-fixture",
            "composed-fixture",
        );
        frame.wing = Some(spec.wing.clone());
        frame.sensitivity = match spec.sensitivity.as_str() {
            "normal" => AdjectiveSensitivity::Normal,
            "restricted" => AdjectiveSensitivity::Restricted,
            other => panic!("unknown sensitivity {other}"),
        };
        let captured = coord.capture(&h, frame, now).expect("capture");
        let mut stable = captured.clone();
        stable.id = spec.id.clone();
        stable.lineage_id = uuid::Uuid::parse_str(&fixture.id(spec.lineage_of.as_deref().unwrap_or(&spec.key))).unwrap();
        stable.filed_at = fixture.time(spec.offset);
        stable.event_time = fixture.time(spec.offset);
        store.add_drawer(&stable, now).expect("add stable drawer");
        store
            .expunge_gated(
                &captured.id,
                "composed-fixture",
                Some("Remove the capture that placed the fixture room"),
                now,
                true,
                AdjectiveSensitivity::Secret, false,
            )
            .expect("expunge capture");
        if spec.state == "superseded" {
            // Filed active, then moved through the gate's own supersede
            // transition: a write may not encode a non-capture state.
            store
                .mutate_state(&spec.id, State::Superseded, RowVerb::Supersede, "composed-fixture", None, now)
                .expect("supersede");
        }
        if spec.span_indexed {
            coord.estate_for(&h).unwrap().set_span_indexed_at(&spec.id, now).expect("set_span_indexed_at");
        }
        if !spec.rows.is_empty() {
            vectors
                .write_span_vectors(&spec.id, &fixture.model_id, &fixture.model_version, &span_inputs(&spec.rows, "fixture"), now)
                .expect("write drawer rows");
        }
    }

    let ordered: Vec<&TunnelSpec> =
        fixture.tunnels.iter().filter(|t| t.tombstoned).chain(fixture.tunnels.iter().filter(|t| !t.tombstoned)).collect();
    for spec in ordered {
        let (source, target) = (fixture.drawer(&spec.source), fixture.drawer(&spec.target));
        let mut t = Tunnel::new(
            spec.id.clone(),
            source.wing.clone(),
            source.room.clone(),
            target.wing.clone(),
            target.room.clone(),
            spec.kind.clone(),
            "composed-fixture".to_string(),
            fixture.time(spec.offset),
        );
        t.kind = kind(&spec.kind);
        t.source_drawer_id = Some(source.id.clone());
        t.target_drawer_id = Some(target.id.clone());
        if spec.tombstoned {
            t.tombstoned_at = Some(fixture.time(spec.offset + 1));
        }
        store.add_tunnel(&t).expect("add tunnel");
    }

    for spec in &fixture.facts {
        let extraction = KGFactExtractionMetadata {
            search_projection: spec.search_projection.clone(),
            search_projection_version: "fixture".to_string(),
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
                "",
                &KGFactOrigin::default(),
                &extraction,
                now,
            )
            .expect("file fact");
        vectors
            .write_span_vectors(&spec.id, &fixture.model_id, &fixture.model_version, &span_inputs(&spec.rows, ""), now)
            .expect("write fact rows");
    }

    if with_corpus {
        // BM25 reads the fixture drawers' own texts and lengths; span/fact
        // scores use the separately stored fixture vectors, not a trained
        // corpus model.
        let corpus = attached_corpus(&coord, &h, vec![EmbeddingModelConfig::Deterministic]);
        for spec in &fixture.drawers {
            assert!(corpus.index_content(&spec.id, now).expect("index"), "fixture drawer {} must index", spec.id);
        }
        register_attached(&mut coord, &h, corpus);
    }
    if with_span {
        coord.register_span_rerank(
            &h,
            Arc::new(FixedQueryEncoder { model_id: fixture.model_id.clone(), vector: fixture.verbs.span_query_vector.clone() }),
            Arc::new(SynapseSpanVectorReader(Arc::clone(&vectors))),
            30,
        );
    }
    Seeded { coord, handle: h, fixture }
}
