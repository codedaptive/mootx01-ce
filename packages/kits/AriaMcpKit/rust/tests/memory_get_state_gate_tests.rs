// codechi:test rit
use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use locus_kit::{adjectives::{State, Trust}, frames::MutationKind};
use substrate_types::RowVerb;
use uuid::Uuid;

use crate::test_support::SelectedV2Session;

const MUTATED_AT: i64 = 1_800_000_000_000;

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

/// Guard, not fail-first: get admits active, pending, contested and accepted;
/// superseded, decayed, expired, rejected and tombstoned return memory_not_found.
// Each lifecycle case provisions its own in-memory estate and encoder.
#[test]
fn memory_get_lifecycle_state_gate() {
    for (name, state, admitted) in [
        ("active", State::Active, true),
        ("pending", State::Pending, true),
        ("contested", State::Contested, true),
        ("accepted", State::Accepted, true),
        ("superseded", State::Superseded, false),
        ("decayed", State::Decayed, false),
        ("expired", State::Expired, false),
        ("rejected", State::Rejected, false),
        ("tombstoned", State::Tombstoned, false),
    ] {
        let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
        let filed = session.call("moot_file_memory", &args![
            "content" => "A lifecycle state gate field observation.",
            "subject" => "A lifecycle state gate observation.",
            "location" => "guard/notes", "impatient" => true
        ]).expect("file dispatches");
        assert_eq!(filed["isError"], false, "{name}: filing: {filed}");
        let mut id = filed["structuredContent"]["data"]["memory_id"]
            .as_str().expect("filing returns id").to_owned();
        let now = MUTATED_AT;

        match state {
            State::Pending => {
                let mut drawer = session.default.store.get_drawer(&id).expect("read seed").expect("seed exists");
                id = Uuid::new_v4().to_string();
                drawer.id = id.clone();
                drawer.lineage_id = Uuid::new_v4();
                drawer.adjective_bitmap = (drawer.adjective_bitmap & !63) | State::Pending.raw_value();
                session.default.store.add_drawer(&drawer, now).expect("pending: add drawer");
            }
            State::Contested | State::Superseded | State::Rejected => {
                let mutations: &[&str] = match state {
                    State::Contested => &["contest"],
                    State::Superseded => &["supersede"],
                    State::Rejected => &["contest", "reject"],
                    _ => unreachable!(),
                };
                for mutation in mutations {
                    let reply = session.call("moot_update_memory", &args!["memory_id" => id.as_str(), "mutation" => *mutation])
                        .expect("mutation dispatches");
                    assert_eq!(reply["isError"], false, "{name}: {mutation}: {reply}");
                }
            }
            State::Accepted => {
                let coord = session.coord.lock().expect("coordinator lock");
                coord.mutate_at(&session.default.handle, &id, MutationKind::CorrectTrust(Trust::Canonical), None, now)
                    .expect("accepted: correct trust");
                coord.mutate_at(&session.default.handle, &id, MutationKind::Accept, None, now)
                    .expect("accepted: accept");
            }
            State::Decayed | State::Expired => {
                let verb = if state == State::Decayed { RowVerb::Decay } else { RowVerb::Expire };
                session.default.store.mutate_state(&id, state, verb, "test", None, now)
                    .unwrap_or_else(|error| panic!("{name}: mutate state: {error}"));
            }
            State::Tombstoned => {
                let reply = session.call("moot_erase_memory", &args!["memory_id" => id.as_str(), "confirmation" => true])
                    .expect("erase dispatches");
                assert_eq!(reply["isError"], false, "{name}: erase: {reply}");
                assert_eq!(reply["structuredContent"]["data"]["outcome"], "tombstoned", "{name}: erase: {reply}");
            }
            State::Active => {}
            _ => unreachable!(),
        }

        if state != State::Active {
            let drawer = session.default.store.get_drawer(&id)
                .unwrap_or_else(|error| panic!("{name}: read state: {error}"))
                .unwrap_or_else(|| panic!("{name}: drawer exists"));
            assert_eq!(State::from_raw(drawer.adjective_bitmap & 63), state, "{name}: seeded state");
        }
        let reply = session.call("moot_memory_get", &args!["memory_id" => id.as_str()])
            .expect("get dispatches");
        assert_eq!(reply["isError"], !admitted, "{name}: get: {reply}");
        if admitted {
            assert_eq!(reply["structuredContent"]["data"]["memories"][0]["state"], name, "{name}: get: {reply}");
        } else {
            assert_eq!(reply["structuredContent"]["error"]["code"], "memory_not_found", "{name}: get: {reply}");
        }
    }
}
