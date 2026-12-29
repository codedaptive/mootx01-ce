//! The participants a sweep drives, their stale guards, and the float swap setup.

use super::*;

/// A test-defined error type: a stale caller guard, or an error the boundary raised.
#[derive(Debug, PartialEq)]
pub(super) enum StaleGuard {
    Stale { expected: i64, found: i64 },
    Owner(SynapseKitError),
}

pub(super) fn guarded<T>(
    store: &VectorStore,
    body: impl FnOnce(&Arc<dyn RowStore>) -> Result<T, StaleGuard>,
) -> Result<T, StaleGuard> {
    store.with_shadow_mutation_transaction(body, StaleGuard::Owner)
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Participant {
    Begin,
    PublishRegistry,
    ClearOwned,
    Abandon,
    Payloads,
    ClaimRegister,
    ClaimRelease,
}

pub(super) const PARTICIPANTS: [Participant; 7] = [
    Participant::Begin,
    Participant::PublishRegistry,
    Participant::ClearOwned,
    Participant::Abandon,
    Participant::Payloads,
    Participant::ClaimRegister,
    Participant::ClaimRelease,
];

impl Participant {
    /// Ordinary setup that gives the participant a transition to make. Returns the building
    /// generation when one is opened.
    pub(super) fn prepare(self, rig: &Rig) -> Option<i64> {
        match self {
            Participant::PublishRegistry | Participant::ClearOwned | Participant::Abandon => {
                let generation = rig.begin(MODEL);
                rig.add(&inputs(MODEL, "shadow", 200, 2));
                Some(generation)
            }
            Participant::ClaimRelease => {
                rig.claims.register_claim(CONSUMER, &claim_key(), NOW_MS).expect("ordinary claim");
                None
            }
            Participant::Begin | Participant::Payloads | Participant::ClaimRegister => None,
        }
    }

    pub(super) fn run(self, rig: &Rig, rows: &Arc<dyn RowStore>, building: Option<i64>) -> Result<(), SynapseKitError> {
        match self {
            Participant::Begin => rig.store.begin_shadow_generation_into(&[MODEL], rows).map(drop),
            Participant::PublishRegistry => rig.store.publish_shadow_registry_into(&[MODEL], rows),
            Participant::ClearOwned => rig
                .store
                .clear_owned_shadow_generation_into(MODEL, building.expect("a building shadow"), rows)
                .map(drop),
            Participant::Abandon => rig.store.abandon_shadow_generation_into(&[MODEL], rows).map(drop),
            Participant::Payloads => rig.store.add_payloads_into(&inputs(MODEL, "session", 210, 1), rows),
            Participant::ClaimRegister => rig.claims.register_claim_into(CONSUMER, &claim_key(), NOW_MS, rows),
            Participant::ClaimRelease => rig.claims.release_claim_into(CONSUMER, &claim_key(), rows),
        }
    }
}

/// Float base and shadow rows above the HNSW threshold, with a graph persisted at the old
/// generation.
pub(super) fn float_swap_setup(rig: &Rig) -> i64 {
    rig.add(&float_inputs(MODEL, "fbase", 0, 8));
    // A foreground float query drains every queued notification first, so no later
    // install moves the model's membership stamp under the rebuild below.
    rig.store.find_nearest_float(&float_vector(0), MODEL, 1, FloatMetric::Cosine).expect("drain");
    rig.store.rebuild_hnsw_index(MODEL).expect("persist the serving graph");
    assert_eq!(rig.graph_generations(MODEL), vec![0], "{}", rig.case("setup graph"));
    let building = rig.begin(MODEL);
    rig.add(&float_inputs(MODEL, "fshadow", 100, 8));
    building
}
