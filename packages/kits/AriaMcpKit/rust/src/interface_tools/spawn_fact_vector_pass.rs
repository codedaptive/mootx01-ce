//! `spawn_fact_vector_pass`: an import tail's fact pass on a background thread.
use super::drive_fact_vector_pass::drive_fact_vector_pass;

/// Run the fact pass of an import tail on a background thread the
/// coordinator keeps (`EstateCoordinator::begin_fact_vector_pass`): the pass
/// opens a derived-rebuild span, so `moot_rebuild_status` reports it, and
/// its thread can be joined through `take_fact_vector_pass_thread`. When a
/// pass already runs for the estate, it is marked to walk the debt once more
/// and no second thread starts. The thread runs `drive_fact_vector_pass`.
pub(crate) fn spawn_fact_vector_pass(
    coord_arc: &std::sync::Arc<std::sync::Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    now: i64,
) {
    let Some(serial) = coord_arc.lock().ok().and_then(|coord| coord.begin_fact_vector_pass(handle)) else {
        return;
    };
    let bg_coord = std::sync::Arc::clone(coord_arc);
    let bg_handle = *handle;
    let spawned = std::thread::Builder::new()
        .name("import-fact-vectors".into())
        .spawn(move || drive_fact_vector_pass(&bg_coord, &bg_handle, now, serial, &|_| {}));
    if let Ok(coord) = coord_arc.lock() {
        match spawned {
            Ok(thread) => coord.attach_fact_vector_pass_thread(handle, serial, thread),
            Err(e) => {
                eprintln!("import: fact vector pass could not start: {e}");
                coord.fact_vector_pass_should_rerun(handle, serial);
            }
        }
    }
}
