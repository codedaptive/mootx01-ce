//! Shared setup of the span-encoder lane tests: an estate provisioned for the
//! encoder whose model never loads (no model directory), reopenable over the
//! same stores; an estate with the encoder row seeded and no vector store; a
//! span encoder that answers every encode as scripted, and a test maker that
//! loads it; and the install of an encoder through the test seam.
//! Over 150 lines: it is the folder's one shared setup for the span-encoder
//! lane tests, and the tests' module list (`main.rs`) is not this file's to grow.
#![allow(dead_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, SpanEncoder};
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::span_rerank::encoder_spec_from_row;
use genius_locus_kit::{DrainStatus, EncoderLane, EstateCoordinator, ModelDirectoryResolving};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

use crate::span_encoder_lane_guard_support::CountingModelResolver;

pub const NOW: i64 = 1_790_000_000_000;
pub const FAKE_MODEL_ID: &str = "fake-span-encoder";

/// No model directory for any model, so activation loads nothing.
struct NoModelResolver;

impl ModelDirectoryResolving for NoModelResolver {
    fn model_dir_for(&self, _model_id: &str) -> Option<PathBuf> {
        None
    }
}

/// A span encoder of model `FAKE_MODEL_ID` that fails every encode with
/// `failure` when set, and otherwise returns a unit vector per text. Counts
/// the encodes that reach it.
pub struct ScriptedSpanEncoder {
    spec: EncoderModelSpec,
    failure: Option<EncoderError>,
    calls: Arc<AtomicUsize>,
}

impl ScriptedSpanEncoder {
    pub fn live() -> Self {
        Self::scripted(None)
    }

    pub fn failing(error: EncoderError) -> Self {
        Self::scripted(Some(error))
    }

    fn scripted(failure: Option<EncoderError>) -> Self {
        let mut spec = encoder_spec_from_row(&EstateCoordinator::default_encoder_model_row(true));
        spec.model_id = FAKE_MODEL_ID.to_string();
        ScriptedSpanEncoder { spec, failure, calls: Arc::new(AtomicUsize::new(0)) }
    }

    /// The count of encodes that reached this encoder, readable after it is installed.
    pub fn calls(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.calls)
    }

    fn answer(&self, count: usize) -> Result<Vec<Vec<f32>>, EncoderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        let mut unit = vec![0.0f32; self.spec.dim];
        unit[0] = 1.0;
        Ok(vec![unit; count])
    }
}

impl SpanEncoder for ScriptedSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec {
        &self.spec
    }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> {
        self.answer(1).map(|mut vectors| vectors.remove(0))
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        self.answer(spans.len())
    }
}

/// The stores an estate opens over, kept so a test can close and reopen it.
pub struct EstateStores {
    drawers: Arc<dyn DrawerStore>,
    backing: Arc<dyn Storage>,
}

impl EstateStores {
    pub fn new() -> Self {
        let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
        let drawers: Arc<dyn DrawerStore> =
            Arc::new(InMemoryDrawerStore::with_storage(storage, NOW, None).unwrap());
        let backing: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
        EstateStores { drawers, backing }
    }

    /// Open the estate in `coord` with the encoder provisioned and wire its
    /// substores; activation finds no model directory, so no encoder loads.
    pub fn open(&self, coord: &mut EstateCoordinator) -> EstateHandle {
        coord.set_model_directory_resolver(Box::new(NoModelResolver));
        let handle = coord
            .open(Arc::clone(&self.drawers), OwnerCredentials::new("span-encoder-lane"), 0, i64::MAX)
            .expect("open");
        coord
            .provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID)
            .expect("provider");
        EstateFormatStore::new(Arc::clone(&self.backing))
            .stamp(EstateFormatVersion::CURRENT, NOW)
            .expect("current format");
        coord
            .wire_glk_substores(&handle, Arc::clone(&self.backing), default_ensemble(), NOW)
            .expect("wire");
        handle
    }
}

/// Capture one drawer of plain words; it owes its span rows.
pub fn capture_drawer(coord: &EstateCoordinator, handle: &EstateHandle) -> String {
    let frame = CaptureFrame::new(
        "span encoder lane drawer content about the alpha project",
        CaptureChannel::Typed,
        "span-encoder-lane",
        LatticeAnchor::udc("000"),
        "span-encoder-lane",
        "test-v1",
    );
    coord.capture(handle, frame, NOW).expect("capture").id
}

/// The detail of the drain lane `name`.
pub fn lane_detail(coord: &EstateCoordinator, handle: &EstateHandle, name: &str) -> Option<String> {
    coord
        .drain_statuses_at(handle, NOW)
        .expect("drain_statuses")
        .into_iter()
        .find(|status| status.name == name)
        .unwrap_or_else(|| panic!("{name} lane"))
        .detail
}

/// Both lanes that report the encoder: `span_encode` and `facts.vectors`.
pub const ENCODER_LANES: [&str; 2] = [DrainStatus::SPAN_ENCODE_NAME, DrainStatus::FACT_VECTORS_NAME];

/// An estate opened with the encoder provisioned and its registry row seeded,
/// but no substores wired, so no vector store is registered.
pub fn open_estate_without_vector_store() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    coord.set_model_directory_resolver(Box::new(CountingModelResolver(Arc::new(AtomicUsize::new(0)))));
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let drawers = Arc::new(InMemoryDrawerStore::with_storage(storage, NOW, None).unwrap());
    let handle = coord.open(drawers, OwnerCredentials::new("span-encoder-lane"), 0, i64::MAX).expect("open");
    coord.provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID).expect("provider");
    assert!(coord.seed_default_encoder_model_if_absent(&handle).expect("seed"));
    (coord, handle)
}

pub fn live_maker(coord: &mut EstateCoordinator) {
    coord.install_span_encoder_maker(Some(Box::new(|_, _, _, _| Ok(Arc::new(ScriptedSpanEncoder::live()) as Arc<dyn SpanEncoder>))));
}

/// Install `encoder` through the seam and return what the recall lane now holds.
pub fn install_and_read(coord: &mut EstateCoordinator, handle: &EstateHandle, encoder: Arc<dyn SpanEncoder>) -> Arc<dyn SpanEncoder> {
    coord.install_span_encoder_for_testing(handle, encoder);
    coord.span_encoder_for_lane(handle, EncoderLane::Recall, NOW).expect("a registered encoder")
}
