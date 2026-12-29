//! `run_case`: one function of 481 lines, kept whole under the small-files
//! conversion's no-logic-change rule.

use locus_kit::adjectives::State;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use locus_kit::tunnel::Tunnel;
use serde_json::Value;
use std::sync::Arc;
use super::support::{str_field, usize_field};

/// Replay one case against a fresh estate. Observations are consumed via
/// `obs_cursor` in order; after all ops the runner asserts that all
/// observations were consumed (each op result advances the cursor by one).
pub(super) fn run_case(case_id: &str, description: &str, ops: &Value, observations: &Value) {
    // Fresh estate for each case — InMemoryDrawerStore allocates its own
    // InMemoryStorage internally; backend identity is visible at the type.
    let store: Arc<InMemoryDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(1_700_000_000, None).unwrap());
    let estate = Estate::create(
        Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("owner"),
        None,
    )
    .unwrap();

    let ops = ops
        .as_array()
        .unwrap_or_else(|| panic!("[{}] ops is not an array", case_id));
    let obs = observations
        .as_array()
        .unwrap_or_else(|| panic!("[{}] observations is not an array", case_id));

    // Captured drawers — indexed by position in the order of capture ops.
    let mut captured: Vec<Drawer> = Vec::new();
    // Observation cursor — consumed in order.
    let mut obs_cursor: usize = 0;

    // Base timestamp incremented per op so every op has a distinct `now`.
    // The increment pattern is intentional — `now` carries a real epoch value,
    // not just an iteration index. The allow suppresses the loop-counter lint.
    let mut now: i64 = 1_700_000_001;

    #[allow(clippy::explicit_counter_loop)]
    for op_val in ops {
        let op_kind = op_val["op"]
            .as_str()
            .unwrap_or_else(|| panic!("[{}] op has no 'op' field", case_id));

        match op_kind {
            "capture" => {
                let content = str_field(op_val, "content", case_id);
                let room = str_field(op_val, "room", case_id);
                let udc = str_field(op_val, "udc", case_id);
                let added_by = str_field(op_val, "addedBy", case_id);
                let embed = str_field(op_val, "embeddingModelID", case_id);

                let frame = CaptureFrame::new(
                    content,
                    CaptureChannel::Typed,
                    room,
                    LatticeAnchor::udc(udc),
                    added_by,
                    embed,
                );
                let drawer = estate
                    .capture(frame, now)
                    .unwrap_or_else(|e| panic!("[{}] capture failed: {:?}", case_id, e));

                // Assert the expected_output.observations entry for this capture.
                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "captured",
                    "[{}] observation kind mismatch at cursor {}; desc={}",
                    case_id,
                    obs_cursor - 1,
                    description
                );
                assert_eq!(
                    drawer.content,
                    obs_entry["expectContent"].as_str().unwrap_or(""),
                    "[{}] captured content mismatch",
                    case_id
                );
                // room resolved from node tree via parent_node_id.
                let node_names = store.resolve_node_names(&[drawer.parent_node_id.clone()]).unwrap();
                let resolved_room = node_names.get(&drawer.parent_node_id)
                    .map(|(_, r)| r.as_str())
                    .unwrap_or("");
                assert_eq!(
                    resolved_room,
                    obs_entry["expectRoom"].as_str().unwrap_or(""),
                    "[{}] captured room mismatch",
                    case_id
                );
                assert_eq!(
                    drawer.udc_code,
                    obs_entry["expectUDC"].as_str().unwrap_or(""),
                    "[{}] captured udc_code mismatch",
                    case_id
                );
                let expect_active = obs_entry["expectStateActive"].as_bool().unwrap_or(true);
                let state = State::from_raw(drawer.adjective_bitmap & 0xF);
                assert_eq!(
                    state == State::Active,
                    expect_active,
                    "[{}] captured state active={} expected={}",
                    case_id,
                    state == State::Active,
                    expect_active
                );

                captured.push(drawer);
            }

            "peek" => {
                let idx = usize_field(op_val, "drawerIndex", case_id);
                let drawer_id = &captured[idx].id;
                let result = store
                    .get_drawer(drawer_id)
                    .unwrap_or_else(|e| panic!("[{}] peek store error: {:?}", case_id, e));

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "peeked",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
                let expect_found = obs_entry["found"].as_bool().unwrap_or(true);
                assert_eq!(
                    result.is_some(),
                    expect_found,
                    "[{}] peek found={} expected={}",
                    case_id,
                    result.is_some(),
                    expect_found
                );
                if let Some(d) = &result {
                    if let Some(expected_content) = obs_entry["expectContent"].as_str() {
                        assert_eq!(
                            d.content, expected_content,
                            "[{}] peek content mismatch",
                            case_id
                        );
                    }
                    if let Some(expect_active) = obs_entry["expectStateActive"].as_bool() {
                        let state = State::from_raw(d.adjective_bitmap & 0xF);
                        assert_eq!(
                            state == State::Active,
                            expect_active,
                            "[{}] peek state active={} expected={}",
                            case_id,
                            state == State::Active,
                            expect_active
                        );
                    }
                }
            }

            "withdraw" => {
                let idx = usize_field(op_val, "drawerIndex", case_id);
                let drawer_id = captured[idx].id.clone();
                let reason = op_val["reason"].as_str();
                estate
                    .withdraw(&drawer_id, reason, now)
                    .unwrap_or_else(|e| panic!("[{}] withdraw failed: {:?}", case_id, e));

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "withdrew",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
            }

            "recallAll" => {
                let room = str_field(op_val, "room", case_id);
                // `.full` hydration is required because the vector observations
                // check `expectFirstContent` — this predicate uses a projected
                // scan at `.structured`, which emits empty content. Tie-body reads
                // supply sort keys, not emitted content.
                let mut frame = RecallFrame::new(vec![
                    Filter::InRoom(room.to_string()),
                    Filter::CurrentlyBelieve,
                    Filter::Unconfirmed,
                ]);
                frame.hydration_level = HydrationLevel::Full;
                let stream = estate.recall(frame, now);
                let rows = stream.collect_all();

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "recalled",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
                let expect_count = usize_field(obs_entry, "expectCount", case_id);
                assert_eq!(
                    rows.len(),
                    expect_count,
                    "[{}] recallAll count: got {} expected {}",
                    case_id,
                    rows.len(),
                    expect_count
                );
                if let Some(first_content) = obs_entry["expectFirstContent"].as_str() {
                    assert!(
                        !rows.is_empty(),
                        "[{}] recallAll expectFirstContent but rows empty",
                        case_id
                    );
                    assert_eq!(
                        rows[0].content, first_content,
                        "[{}] recallAll first content mismatch",
                        case_id
                    );
                }
            }

            "recallPaged" => {
                let room = str_field(op_val, "room", case_id);
                let page_size = usize_field(op_val, "pageSize", case_id);
                // `.full` hydration: same reason as recallAll above — the vector
                // observations check `expectContents`, which `.structured`
                // would return as empty strings (spec § 7.3).
                let mut frame = RecallFrame::new(vec![
                    Filter::InRoom(room.to_string()),
                    Filter::CurrentlyBelieve,
                    Filter::Unconfirmed,
                ]);
                frame.limit = Some(page_size);
                frame.hydration_level = HydrationLevel::Full;
                let stream = estate.recall(frame, now);
                // Drain all pages and concatenate into one flat list.
                let rows = stream.collect_all();

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "recallPaged",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
                let expect_total = usize_field(obs_entry, "expectTotal", case_id);
                assert_eq!(
                    rows.len(),
                    expect_total,
                    "[{}] recallPaged total: got {} expected {}",
                    case_id,
                    rows.len(),
                    expect_total
                );
                if let Some(expect_contents) = obs_entry["expectContents"].as_array() {
                    let got_contents: Vec<&str> = rows.iter().map(|d| d.content.as_str()).collect();
                    let want_contents: Vec<&str> = expect_contents
                        .iter()
                        .map(|v| v.as_str().unwrap_or(""))
                        .collect();
                    assert_eq!(
                        got_contents, want_contents,
                        "[{}] recallPaged contents ordering mismatch",
                        case_id
                    );
                }
            }

            "addTunnel" => {
                let id = str_field(op_val, "id", case_id);
                let source_wing = str_field(op_val, "sourceWing", case_id);
                let source_room = str_field(op_val, "sourceRoom", case_id);
                let target_wing = str_field(op_val, "targetWing", case_id);
                let target_room = str_field(op_val, "targetRoom", case_id);
                let label = str_field(op_val, "label", case_id);
                let added_by = str_field(op_val, "addedBy", case_id);
                let filed_at = op_val["filedAtEpoch"].as_i64().unwrap_or(now);

                let tunnel = Tunnel::new(
                    id.to_string(),
                    source_wing.to_string(),
                    source_room.to_string(),
                    target_wing.to_string(),
                    target_room.to_string(),
                    label.to_string(),
                    added_by.to_string(),
                    filed_at,
                );
                store
                    .add_tunnel(&tunnel)
                    .unwrap_or_else(|e| panic!("[{}] addTunnel failed: {:?}", case_id, e));

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "tunnelAdded",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
                let expect_id = obs_entry["id"].as_str().unwrap_or("");
                assert_eq!(
                    tunnel.id, expect_id,
                    "[{}] tunnelAdded id mismatch",
                    case_id
                );
            }

            "tunnelsFromRoom" => {
                let source_wing = str_field(op_val, "sourceWing", case_id);
                let source_room = str_field(op_val, "sourceRoom", case_id);
                let tunnels = store
                    .tunnels_from_wing_room(source_wing, source_room)
                    .unwrap_or_else(|e| panic!("[{}] tunnelsFromRoom failed: {:?}", case_id, e));

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "traversed",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
                let empty_arr: Vec<Value> = vec![];
                let expect_ids: Vec<&str> = obs_entry["expectIds"]
                    .as_array()
                    .unwrap_or(&empty_arr)
                    .iter()
                    .map(|v| v.as_str().unwrap_or(""))
                    .collect();
                let got_ids: Vec<&str> = tunnels.iter().map(|t| t.id.as_str()).collect();
                assert_eq!(
                    got_ids, expect_ids,
                    "[{}] tunnelsFromRoom ids mismatch",
                    case_id
                );
            }

            "tunnelsFromWing" => {
                let source_wing = str_field(op_val, "sourceWing", case_id);
                let tunnels = store
                    .tunnels_from_wing(source_wing)
                    .unwrap_or_else(|e| panic!("[{}] tunnelsFromWing failed: {:?}", case_id, e));

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "traversed",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
                let empty_arr: Vec<Value> = vec![];
                let expect_ids: Vec<&str> = obs_entry["expectIds"]
                    .as_array()
                    .unwrap_or(&empty_arr)
                    .iter()
                    .map(|v| v.as_str().unwrap_or(""))
                    .collect();
                let got_ids: Vec<&str> = tunnels.iter().map(|t| t.id.as_str()).collect();
                assert_eq!(
                    got_ids, expect_ids,
                    "[{}] tunnelsFromWing ids mismatch",
                    case_id
                );
            }

            "tunnelsToWing" => {
                let target_wing = str_field(op_val, "targetWing", case_id);
                let tunnels = store
                    .tunnels_to_wing(target_wing)
                    .unwrap_or_else(|e| panic!("[{}] tunnelsToWing failed: {:?}", case_id, e));

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "traversed",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
                let empty_arr: Vec<Value> = vec![];
                let expect_ids: Vec<&str> = obs_entry["expectIds"]
                    .as_array()
                    .unwrap_or(&empty_arr)
                    .iter()
                    .map(|v| v.as_str().unwrap_or(""))
                    .collect();
                let got_ids: Vec<&str> = tunnels.iter().map(|t| t.id.as_str()).collect();
                assert_eq!(
                    got_ids, expect_ids,
                    "[{}] tunnelsToWing ids mismatch",
                    case_id
                );
            }

            "addKGFact" => {
                let id = str_field(op_val, "id", case_id);
                let subject = str_field(op_val, "subject", case_id);
                let predicate = str_field(op_val, "predicate", case_id);
                let object = str_field(op_val, "object", case_id);
                let src_idx = usize_field(op_val, "sourceDrawerIndex", case_id);
                let filed_at = op_val["filedAtEpoch"].as_i64().unwrap_or(now);

                let source_drawer_id = captured[src_idx].id.clone();
                let fact = KGFact::new(
                    id.to_string(),
                    subject.to_string(),
                    predicate.to_string(),
                    object.to_string(),
                    source_drawer_id,
                    filed_at,
                );
                store
                    .add_kg_fact(&fact)
                    .unwrap_or_else(|e| panic!("[{}] addKGFact failed: {:?}", case_id, e));

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "kgFactAdded",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
                let expect_id = obs_entry["id"].as_str().unwrap_or("");
                assert_eq!(fact.id, expect_id, "[{}] kgFactAdded id mismatch", case_id);
            }

            "kgFactsForDrawer" => {
                let src_idx = usize_field(op_val, "sourceDrawerIndex", case_id);
                let source_drawer_id = &captured[src_idx].id;
                let facts = store
                    .kg_facts_for_drawer(source_drawer_id)
                    .unwrap_or_else(|e| panic!("[{}] kgFactsForDrawer failed: {:?}", case_id, e));

                let obs_entry = &obs[obs_cursor];
                obs_cursor += 1;
                assert_eq!(
                    obs_entry["kind"].as_str().unwrap_or(""),
                    "kgFactList",
                    "[{}] observation kind mismatch at cursor {}",
                    case_id,
                    obs_cursor - 1
                );
                let empty_arr: Vec<Value> = vec![];
                let expect_ids: Vec<&str> = obs_entry["expectIds"]
                    .as_array()
                    .unwrap_or(&empty_arr)
                    .iter()
                    .map(|v| v.as_str().unwrap_or(""))
                    .collect();
                let got_ids: Vec<&str> = facts.iter().map(|f| f.id.as_str()).collect();
                assert_eq!(
                    got_ids, expect_ids,
                    "[{}] kgFactsForDrawer ids mismatch",
                    case_id
                );
            }

            unknown => {
                panic!("[{}] unknown op kind '{}'", case_id, unknown);
            }
        }

        // Advance the deterministic clock per op.
        now += 1;
    }

    // All observations must have been consumed.
    assert_eq!(
        obs_cursor,
        obs.len(),
        "[{}] {} observations unconsumed after replay; desc={}",
        case_id,
        obs.len() - obs_cursor,
        description
    );
}
