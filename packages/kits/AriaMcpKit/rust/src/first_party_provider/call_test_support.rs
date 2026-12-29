//! Fixtures the first-party provider's unit tests share: an in-memory host,
//! an admitted call, and captured or proposed memories.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use moot_product_identity::settings::ProductSettings;
use uuid::Uuid;
use locus_kit::{adjectives::{State, Trust}, drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};
use crate::{community_handler::FirstPartyRecallPolicy, estate_posture::EstatePosture, estate_registry::EstateRegistry, v2::{operation::V2OperationEffect, render::V2ResultMeta}};
use super::{call::Call, ProviderHost, Sessions};

pub(super) fn with_host<R>(f: impl FnOnce(&ProviderHost<'_>) -> R) -> R {
    let registry = EstateRegistry::new_inmemory();
    let sessions = Sessions::new();
    let host = ProviderHost {
        registry: &registry,
        posture: EstatePosture::Live,
        reference_expansion_limits: ReferenceExpansionLimits::from_settings(&ProductSettings::default()),
        sessions: &sessions,
    };
    f(&host)
}

pub(super) fn with_call<R>(name: &str, f: impl FnOnce(&Call<'_>) -> R) -> R {
    with_call_under(FirstPartyRecallPolicy::NO_GRANT, name, f)
}

pub(super) fn with_call_under<R>(policy: FirstPartyRecallPolicy, name: &str, f: impl FnOnce(&Call<'_>) -> R) -> R {
    with_host(|host| {
        let session = host.sessions.admit(Uuid::from_u128(1), Uuid::from_bytes(host.registry.default.handle.estate_uuid)).unwrap();
        let call = Call { host, session: &session, name, policy, now_millis: 1_000,
            meta: V2ResultMeta::incomplete("1.3.0", "digest", V2OperationEffect::Read) };
        f(&call)
    })
}

pub(super) fn capture_memory(call: &Call<'_>, text: &str) -> String {
    let frame = CaptureFrame::new(text, CaptureChannel::Actuator, "test", LatticeAnchor::udc("000"), "test", "default");
    call.host.registry.default.coord.lock().unwrap()
        .capture(&call.host.registry.default.handle, frame, crate::dispatch::wall_now()).unwrap().id
}

pub(super) fn proposed_memory(call: &Call<'_>, state: State) -> String {
    proposed_memory_for_host(call.host, state)
}

pub(super) fn proposed_memory_for_host(host: &ProviderHost<'_>, state: State) -> String {
    let frame = CaptureFrame::new("proposal seed", CaptureChannel::Actuator, "test", LatticeAnchor::udc("000"), "test", "default");
    let id = host.registry.default.coord.lock().unwrap()
        .capture(&host.registry.default.handle, frame, crate::dispatch::wall_now()).unwrap().id;
    let store = &host.registry.default.store;
    let mut drawer = store.get_drawer(&id).unwrap().unwrap();
    drawer.id = Uuid::new_v4().to_string();
    drawer.lineage_id = Uuid::new_v4();
    drawer.adjective_bitmap = (drawer.adjective_bitmap & !(63 | (63 << 18)))
        | state.raw_value() | (Trust::Proposed.raw_value() << 18);
    store.add_drawer(&drawer, crate::dispatch::wall_now()).unwrap();
    drawer.id
}

