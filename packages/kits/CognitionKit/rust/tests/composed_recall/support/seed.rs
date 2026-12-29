//! `seed()` builds the one estate every composed-recall case reads. This file
//! is over 150 lines because `seed()` alone is about 160: its drawer, tunnel,
//! fact, corpus and second-coordinator steps share the coordinator, store,
//! vector store and corpus it builds, so splitting it would need new logic
//! (parameters and return values between the parts), not a move.

use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use corpus_kit_providers::RandomIndexingProvider;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::span_rerank::SynapseSpanVectorReader;
use locus_kit::adjectives::{AdjectiveSensitivity, State};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::encoder_model_store::{EncoderModelRow, EncoderModelStore, Pooling};
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::{KGFactExtractionMetadata, KGFactOrigin};
use locus_kit::tunnel::Tunnel;
use substrate_lib::row_state::RowVerb;
use synapsekit::VectorStore;

use crate::support::attached_corpus::attached_corpus;

use super::estate_fixture::{kind, EstateFixture, TunnelSpec};
use super::seeded_pair::{memory_storage, span_inputs, FixedQueryEncoder, Seeded, SeededPair};

/// Build one read-only fixture with independent span-registration states.
pub(crate) fn seed() -> SeededPair {
    let fixture = Arc::new(EstateFixture::load());
    let now = fixture.time_ms(0);
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(now, None).unwrap());
    let storage = store.storage().expect("InMemoryDrawerStore exposes its storage");
    let h = coord.open(Arc::clone(&store), OwnerCredentials::new("composed-recall-fixture"), 0, 100).expect("open");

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
        frame.sensitivity = if spec.sensitivity == "restricted" {
            AdjectiveSensitivity::Restricted
        } else {
            AdjectiveSensitivity::Normal
        };
        let captured = coord.capture(&h, frame, now).expect("capture");
        let mut stable = captured.clone();
        stable.id = spec.id.clone();
        stable.lineage_id = uuid::Uuid::parse_str(&fixture.id(spec.lineage_of.as_deref().unwrap_or(&spec.key))).unwrap();
        stable.filed_at = fixture.time_ms(spec.offset);
        stable.event_time = fixture.time_ms(spec.offset);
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
            fixture.time_ms(spec.offset),
        );
        t.kind = kind(&spec.kind);
        t.source_drawer_id = Some(source.id.clone());
        t.target_drawer_id = Some(target.id.clone());
        if spec.tombstoned {
            t.tombstoned_at = Some(fixture.time_ms(spec.offset + 1));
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

    // The attached corpus reads the filed rows, so it is built and indexed
    // once every fixture drawer is in place under its fixed id.
    let corpus = attached_corpus(
        &coord,
        &h,
        vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }],
    );
    for spec in &fixture.drawers {
        corpus.index_content(&spec.id, now).expect("index");
    }
    corpus.reindex(now).expect("reindex");
    coord.register_corpus(&h, Arc::clone(&corpus)).expect("register the attached corpus");
    coord.register_span_rerank(
        &h,
        Arc::new(FixedQueryEncoder { model_id: fixture.model_id.clone(), vector: fixture.verbs.span_query_vector.clone() }),
        Arc::new(SynapseSpanVectorReader(Arc::clone(&vectors))),
        30,
    );

    let mut without_span = EstateCoordinator::new();
    let unregistered = without_span
        .open(store, OwnerCredentials::new("composed-recall-fixture"), 0, 100)
        .expect("open without span");
    without_span.register_vector_store(&unregistered, vectors);
    without_span
        .register_corpus(&unregistered, corpus)
        .expect("register the attached corpus on the span-less coordinator");
    SeededPair {
        without_span: Seeded { coord: without_span, handle: unregistered, fixture: Arc::clone(&fixture) },
        with_span: Seeded { coord, handle: h, fixture },
    }
}
