use std::collections::BTreeMap;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::State;
use locus_kit::drawer::Drawer;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use neuron_kit::preference_cap_records::preference_cap_records;
use neuron_kit::preference_producer::PreferenceRecord;
use neuron_kit::{learned_preference, representation_bias, CategoryBias};

use crate::error::{RecipeRunError, SubstrateError};

use super::BiasReport;

fn room_counts(drawers: &[Drawer]) -> Vec<(String, f64)> {
    let mut m: BTreeMap<String, f64> = BTreeMap::new();
    for d in drawers {
        *m.entry(d.parent_node_id.clone()).or_insert(0.0) += 1.0;
    }
    m.into_iter().collect()
}

fn frame_for(state: State) -> RecallFrame {
    // Unconfirmed admits freshly-captured rows (suppresses the default
    // user-confirmed ceiling); the State filter selects active vs withdrawn.
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed, Filter::State(state)]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}

fn confirmed_frame() -> RecallFrame {
    // The endorsement signal: rows the user confirmed (still active). The
    // UserConfirmed filter admits exactly the confirmed set, the complement of
    // the Unconfirmed frame above.
    let mut f = RecallFrame::new(vec![Filter::UserConfirmed, Filter::State(State::Active)]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}

/// Compute the estate's representation bias (active rooms vs `reference`),
/// dismissal rates (withdrawn rooms), and learned preference (Bradley-Terry
/// over confirmations vs withdrawals). Read-only; recall failure →
/// `RecipeRunError::Substrate`.
///
/// `now` is the caller's instant in epoch MILLISECONDS, the unit of the
/// LocusKit recall clock. It drives the three recalls and, converted to epoch
/// seconds, the Bradley-Terry telemetry timestamp. This recipe never reads the
/// clock itself: the caller's clock is the only clock, read once at the access
/// surface and passed down as `now`. An engine never reads the wall clock.
pub fn run_bias(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    reference: &[(String, f64)],
    now: i64,
) -> Result<BiasReport, RecipeRunError> {
    let active = coord
        .recall(handle, frame_for(State::Active), now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
    let confirmed = coord
        .recall(handle, confirmed_frame(), now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
    let withdrawn = coord
        .recall(handle, frame_for(State::Withdrawn), now)
        .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;

    let active_counts = room_counts(&active);
    let biases = representation_bias(&active_counts, reference);
    let biased_for: Vec<CategoryBias> = biases.iter().filter(|b| b.bias > 0.0).cloned().collect();
    let biased_against: Vec<CategoryBias> =
        biases.iter().filter(|b| b.bias < 0.0).cloned().collect();

    // Dismissal: withdrawn / (active + withdrawn) per room.
    let active_by_room: BTreeMap<String, f64> = active_counts.iter().cloned().collect();
    let withdrawn_by_room: BTreeMap<String, f64> = room_counts(&withdrawn).into_iter().collect();
    let mut dismissal: Vec<(String, f64)> = withdrawn_by_room
        .iter()
        .map(|(room, w)| {
            let a = active_by_room.get(room).copied().unwrap_or(0.0);
            (room.clone(), w / (a + w))
        })
        .collect();
    dismissal.sort_by(|x, y| {
        y.1.partial_cmp(&x.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| x.0.cmp(&y.0))
    });

    // Learned preference: per-room curation record (confirmations as
    // endorsements, withdrawals as dismissals) over the union of every room
    // that appears in any of the three sets — so an active-but-uncurated room
    // is reported at neutral rather than omitted.
    let confirmed_by_room: BTreeMap<String, f64> = room_counts(&confirmed).into_iter().collect();
    let mut rooms: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    rooms.extend(active_by_room.keys().cloned());
    rooms.extend(confirmed_by_room.keys().cloned());
    rooms.extend(withdrawn_by_room.keys().cloned());
    let records: Vec<PreferenceRecord> = rooms
        .into_iter()
        .map(|room| {
            let endorsements = confirmed_by_room.get(&room).copied().unwrap_or(0.0) as i64;
            let dismissals = withdrawn_by_room.get(&room).copied().unwrap_or(0.0) as i64;
            PreferenceRecord {
                label: room,
                endorsements,
                dismissals,
            }
        })
        .collect();
    let capped = preference_cap_records(records);
    let tuples: Vec<(String, i64, i64)> = capped
        .into_iter()
        .map(|r| (r.label, r.endorsements, r.dismissals))
        .collect();
    // `now` is epoch milliseconds (the recall clock's unit), but NeuronKit's
    // `learned_preference` stamps its Bradley-Terry telemetry in epoch SECONDS.
    // Convert here, matching the Swift port's `Date.timeIntervalSince1970`.
    // Passing `now` unconverted would stamp the telemetry about 1000 times too
    // far in the future.
    let now_epoch_secs = now as f64 / 1000.0;
    let learned = learned_preference(&tuples, now_epoch_secs)
        .map_err(|e| SubstrateError::new("learned_preference", format!("{e:?}")))?;

    Ok(BiasReport {
        biased_for,
        biased_against,
        dismissal,
        learned,
    })
}
