use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::span_rerank::{SpanRerankEncoding, SpanRerankError};
use locus_kit::adjectives::State;
use locus_kit::filter::Filter;
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, EstateConfiguration, Storage};
use synapsekit::SpanVectorInput;

use super::cases::FilterSpec;
use super::estate_fixture::{EstateFixture, Row};
use super::seed::seed;

// MARK: - Seeding

/// A query encoder that returns one fixed vector: the span score reads rows,
/// never a model.
pub(crate) struct FixedQueryEncoder {
    pub(crate) model_id: String,
    pub(crate) vector: Vec<f32>,
}

impl SpanRerankEncoding for FixedQueryEncoder {
    fn model_id(&self) -> &str {
        &self.model_id
    }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, SpanRerankError> {
        Ok(self.vector.clone())
    }
}

pub(crate) struct Seeded {
    pub(crate) coord: EstateCoordinator,
    pub(crate) handle: EstateHandle,
    pub(crate) fixture: Arc<EstateFixture>,
}

pub(crate) struct SeededPair {
    pub(crate) without_span: Seeded,
    pub(crate) with_span: Seeded,
}

impl SeededPair {
    pub(crate) fn get(&self, with_span: bool) -> &Seeded {
        if with_span { &self.with_span } else { &self.without_span }
    }
}

pub(crate) fn memory_storage() -> Arc<dyn Storage> {
    Arc::new(InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)))
}

pub(crate) fn span_inputs(rows: &[Row], content_version: &str) -> Vec<SpanVectorInput> {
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

/// Recall and refusal cases share one fixture initialization. One mutex guards
/// both span-registration coordinators because they share a store and corpus:
/// their reads are serialised even when they select different span states.
/// The mutex does not serialise unrelated tests.
pub(crate) fn shared_seed() -> MutexGuard<'static, SeededPair> {
    static SEEDED: OnceLock<Mutex<SeededPair>> = OnceLock::new();
    match SEEDED.get_or_init(|| Mutex::new(seed())).lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// The case's filter: currently-believed rows (plus superseded ones when
/// asked), bounded before the `event_before` offset (as an epoch-ms
/// `EventBefore`) when set.
pub(crate) fn filter(spec: &FilterSpec, fixture: &EstateFixture) -> Filter {
    let state = if spec.admit_superseded {
        Filter::Any(vec![Filter::CurrentlyBelieve, Filter::State(State::Superseded)])
    } else {
        Filter::CurrentlyBelieve
    };
    match spec.event_before {
        Some(before) => Filter::All(vec![state, Filter::EventBefore(fixture.time_ms(before))]),
        None => state,
    }
}
