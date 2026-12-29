//! `admin_estate_entries`: the `hosted` entries of GET /api/admin/estates.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{EstateCoordinator, EstateHandle, EstateMountState};
use serde_json::Value;

use crate::estate_host::{EstateDutyState, EstateHostStatus};
use crate::estate_registry::{EstateRegistry, EstateStorageBackend};

/// The estates this serve names, one entry each.
///
/// The default estate is listed first. The rest are the union, by UUID, of the
/// estates registered with the dispatcher and the estates the host roster serves,
/// sorted ascending by UUID text. Nothing else is listed, so an estate the
/// coordinator holds that this serve neither registered nor hosts is absent.
///
/// Each entry reads its mount state from the coordinator. An estate the
/// coordinator no longer holds (its host closed it, its start failed, or it was
/// closed under the dispatcher) reports `closed` for backend and mount state. The
/// duty state is the rostered host's current state, or `unhosted` when no roster
/// entry serves the estate. The words are the shared fixture
/// `Tests/Conformance/aria_admin_estates_shape.json`, which the Swift port reads too.
pub(crate) fn admin_estate_entries(
    registry: &EstateRegistry,
    roster: &[EstateHostStatus],
) -> Vec<Value> {
    let default = &registry.default;
    let duty_for = |estate_id: uuid::Uuid| -> EstateDutyState {
        roster
            .iter()
            .find(|status| status.estate_id == estate_id)
            .map_or(EstateDutyState::Unhosted, |status| status.duty_state())
    };
    let mut hosted = vec![admin_entry(
        default.estate_id,
        &default.estate_name,
        default.backend,
        default.handle,
        &default.coord,
        duty_for(default.estate_id),
    )];
    // Keyed by the UUID text, so iteration is the contract's ascending order. An
    // estate both registered and rostered is one entry: the registry supplies its
    // name, backend and handle, and the roster supplies its duty state.
    let mut others: BTreeMap<String, Value> = BTreeMap::new();
    for estate in registry.extras.values().filter(|estate| estate.estate_id != default.estate_id) {
        others.entry(estate.estate_id.to_string()).or_insert_with(|| {
            admin_entry(
                estate.estate_id,
                &estate.estate_name,
                estate.backend,
                estate.handle,
                &estate.coord,
                duty_for(estate.estate_id),
            )
        });
    }
    for status in roster.iter().filter(|status| status.estate_id != default.estate_id) {
        others.entry(status.estate_id.to_string()).or_insert_with(|| {
            admin_entry(
                status.estate_id,
                &status.estate_name,
                status.backend,
                status.handle,
                &status.coord,
                status.duty_state(),
            )
        });
    }
    hosted.extend(others.into_values());
    hosted
}

/// One entry. The mount state and the open backend come from the coordinator. A
/// coordinator that no longer holds the estate reports `closed` for both, which
/// is the fixture's `closedEntry`.
fn admin_entry(
    estate_id: uuid::Uuid,
    estate_name: &str,
    backend: EstateStorageBackend,
    handle: EstateHandle,
    coord: &Arc<Mutex<EstateCoordinator>>,
    duty: EstateDutyState,
) -> Value {
    /// The `backend` and `mountState` word for an estate that is no longer open.
    const CLOSED: &str = "closed";

    let mount_state = match coord.lock() {
        Ok(guard) => guard.mount_state(&handle),
        Err(poisoned) => poisoned.into_inner().mount_state(&handle),
    };
    let (backend_label, mount_word) = match mount_state {
        Some(state) => (backend.label(), mount_state_word(state)),
        None => (CLOSED, CLOSED),
    };
    // Swift writes these keys sorted (SortedJSON). Collecting from a BTreeMap
    // inserts them sorted, so the order holds whether serde_json's Map keeps
    // insertion order (`preserve_order`) or sorts its keys itself.
    let entry: BTreeMap<&str, Value> = BTreeMap::from([
        ("estateUUID", Value::from(estate_id.to_string())),
        ("estateName", Value::from(estate_name)),
        ("kind", Value::from("GLK")),
        ("backend", Value::from(backend_label)),
        ("mountState", Value::from(mount_word)),
        ("dutyState", Value::from(duty.label())),
    ]);
    Value::Object(entry.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}

/// The fixture word for a GeniusLocusKit mount state. Every state has its own
/// word, `unmounted` included. An estate the coordinator still holds in that
/// state is listed as `unmounted`, not as `closed`; `closed` is reserved for an
/// estate the coordinator no longer holds at all.
fn mount_state_word(state: EstateMountState) -> &'static str {
    match state {
        EstateMountState::Mounted => "mounted",
        EstateMountState::Quiesced => "quiesced",
        EstateMountState::Draining => "draining",
        EstateMountState::Unmounted => "unmounted",
    }
}
