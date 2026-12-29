use std::collections::HashMap;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use substrate_ml::random_walks::RandomWalks;
use substrate_types::fnv;
use substrate_types::row::RowId;
use uuid::Uuid;

use crate::capability::{shipped_capabilities, verify_capabilities, NeuronKitCapability};
use crate::error::{RecipeRunError, SubstrateError};

use super::{ExploratoryRecallOutput, ExploratoryResult};

/// Maximum walk steps accepted from caller input. Walk cost is O(steps), and
/// visit counts add little drawer differentiation past about 50k steps on a
/// realistic estate graph. Larger requests are clamped, not rejected, so
/// they degrade instead of panicking.
const MAX_WALK_STEPS: usize = 50_000;

/// Run the `recall_exploratory` recipe: read the tunnel graph for `wing`,
/// build a RowId adjacency, and walk with restart from `seed_drawer_id`.
///
/// Parameters:
/// - `coord`                — the estate coordinator (used for tunnel recall).
/// - `handle`               — the estate handle.
/// - `wing`                 — the wing whose tunnel graph to walk over.
/// - `seed_drawer_id`       — UUID string of the starting drawer.
/// - `steps`                — number of walk steps.
/// - `restart_probability`  — teleport-home probability per step, in [0, 1).
/// - `k`                    — top-k results to return (0 = all except seed).
///
/// Returns an `ExploratoryRecallOutput` or a `RecipeRunError`.
pub fn run_exploratory_recall(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    wing: &str,
    seed_drawer_id: &str,
    steps: usize,
    restart_probability: f32,
    k: usize,
) -> Result<ExploratoryRecallOutput, RecipeRunError> {
    // B-5: verify capability before any estate touch.
    verify_capabilities(
        &[NeuronKitCapability::ExploratoryRecall],
        &shipped_capabilities(),
    )
    .map_err(|e| SubstrateError::new("capability_gate", format!("{e:?}")))?;

    // Sanitise walk parameters before walk_with_restart. Unvalidated values:
    //   - steps == 0 would produce no visits.
    //   - steps far above MAX_WALK_STEPS costs O(steps) CPU (DoS).
    //   - restart_probability >= 1.0 means the walk always teleports and never
    //     progresses; below 0.0 gives undefined PRNG behaviour in the engine.
    // Clamp rather than return Err, so the recipe degrades instead of failing.
    let safe_steps = steps.clamp(1, MAX_WALK_STEPS);
    let safe_restart = restart_probability.clamp(0.0_f32, 0.999_f32);

    // Read tunnels through the coordinator, not the substrate directly (I-2).
    let tunnels = coord
        .recall_tunnels(handle, wing)
        .map_err(|e| SubstrateError::new("recall_tunnels", format!("{e:?}")))?;

    // The RowId wraps the UUID's big-endian u128 value.
    let seed_uuid = Uuid::parse_str(seed_drawer_id)
        .map_err(|e| SubstrateError::new("seed_drawer_id_parse", format!("{e}")))?;
    let seed_row_id = RowId(seed_uuid.as_u128());

    // Edges: tunnels whose source and target drawer ids are both present and
    // parse as UUIDs. The walk samples neighbors uniformly.
    let mut adjacency: HashMap<RowId, Vec<RowId>> = HashMap::new();
    for tunnel in &tunnels {
        if let (Some(src_str), Some(tgt_str)) =
            (&tunnel.source_drawer_id, &tunnel.target_drawer_id)
        {
            if let (Ok(src_uuid), Ok(tgt_uuid)) = (
                Uuid::parse_str(src_str),
                Uuid::parse_str(tgt_str),
            ) {
                let src = RowId(src_uuid.as_u128());
                let tgt = RowId(tgt_uuid.as_u128());
                adjacency.entry(src).or_default().push(tgt);
            }
        }
    }

    // A seed absent from the graph returns an empty result without walking.
    if !adjacency.contains_key(&seed_row_id) {
        return Ok(ExploratoryRecallOutput {
            results: vec![],
            visited_count: 0,
        });
    }

    // RNG seed: FNV hash64 of the UUID string, not a wall clock (B-6).
    let rng_seed = fnv::hash64(seed_drawer_id);

    // Walk with the clamped safe_steps and safe_restart. The engine owns the math (B-1, I-1).
    let visits = RandomWalks::walk_with_restart(
        seed_row_id,
        safe_steps,
        safe_restart,
        rng_seed,
        &adjacency,
    );

    // Rank by visit count descending, excluding the seed. Ties break on
    // drawer_id ascending, so the output is deterministic.
    let visited_count = visits.len();
    let mut ranked: Vec<ExploratoryResult> = visits
        .into_iter()
        .filter(|(row_id, _)| *row_id != seed_row_id)
        .map(|(row_id, count)| {
            let uuid = Uuid::from_u128(row_id.0);
            ExploratoryResult {
                drawer_id: uuid.to_string(),
                visit_count: count,
            }
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.visit_count
            .cmp(&a.visit_count)
            .then_with(|| a.drawer_id.cmp(&b.drawer_id))
    });
    if k > 0 {
        ranked.truncate(k);
    }

    Ok(ExploratoryRecallOutput {
        results: ranked,
        visited_count,
    })
}
