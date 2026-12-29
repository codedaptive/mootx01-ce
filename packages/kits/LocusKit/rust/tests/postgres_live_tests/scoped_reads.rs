// codechi:test zit
//! Wing- and room-scoped reads on a `PostgresDrawerStore` return their rows.

use std::sync::Arc;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_postgres::PostgresDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::filter::{Filter, RecallFrame};
use super::support::{NOW, url, unique, frame};

#[test]
fn live_wing_and_room_scoped_reads_return_their_rows() {
    let Some(url) = url() else { return };
    // Captures append audit events to the shared estate. Holding the process
    // lock keeps them out of the live upgrade case's audit-log count.
    let _serial = crate::serial::global_lock();
    let store = Arc::new(PostgresDrawerStore::from_connection_string(&url, NOW, None).expect("store"));
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), None)
        .expect("estate");
    // Per-run wing names: the database is shared, so a fixed name would also
    // read the drawers other runs filed there.
    let (alpha, beta) = (unique("alpha"), unique("beta"));
    let alpha_notes = estate.capture(frame("alpha notes drawer", &alpha, "notes"), NOW).expect("alpha notes");
    let alpha_drafts = estate.capture(frame("alpha drafts drawer", &alpha, "drafts"), NOW + 1).expect("alpha drafts");
    for i in 0..3i64 {
        estate.capture(frame("a beta drawer", &beta, "notes"), NOW + 2 + i).expect("beta");
    }

    // The forward itself: the drawer's node resolves to its wing and room.
    let names = store.resolve_node_names(&[alpha_notes.parent_node_id.clone()]).expect("names");
    assert_eq!(names.get(&alpha_notes.parent_node_id),
               Some(&(alpha.clone(), "notes".to_string())));

    let read = |filters: Vec<Filter>| -> Vec<String> {
        let mut ids: Vec<String> = estate.recall(RecallFrame::new(filters), NOW + 10_000)
            .collect_all().into_iter().map(|d| d.id).collect();
        ids.sort();
        ids
    };
    let mut alpha_ids = vec![alpha_notes.id.clone(), alpha_drafts.id.clone()];
    alpha_ids.sort();
    let wing = read(vec![Filter::Unconfirmed, Filter::InWing(alpha.clone())]);
    let room = read(vec![Filter::Unconfirmed, Filter::InWing(alpha.clone()), Filter::InRoom("notes".to_string())]);
    let beta = read(vec![Filter::Unconfirmed, Filter::InWing(beta.clone())]);
    eprintln!("live_wing_and_room_scoped_reads_return_their_rows: wing alpha {} rows, room alpha/notes {} rows, wing beta {} rows",
              wing.len(), room.len(), beta.len());
    assert_eq!(wing, alpha_ids, "wing-scoped read");
    assert_eq!(room, vec![alpha_notes.id.clone()], "room-scoped read");
    assert_eq!(beta.len(), 3, "the other wing's rows");

    // The store's own scoped reads, which the evaluator's scope-first load uses.
    assert_eq!(store.drawers_in_wing(&alpha).expect("in wing").len(), 2);
    assert_eq!(store.drawers_in_wing_room(&alpha, "notes").expect("in room").len(), 1);
}
