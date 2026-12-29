//! `drive_fact_vector_pass`: the body of the background fact pass.
use super::fact_pass_page::FactPassPage;
use super::run_fact_vector_pass::run_fact_vector_pass;

/// The body of the background fact pass `serial` (the thread
/// `spawn_fact_vector_pass` starts): walks the debt (`run_fact_vector_pass`
/// with the pass's serial) until `fact_vector_pass_should_rerun` says it is
/// done, which also closes the span the pass opened. Before each page the
/// walk checks that its serial is still the estate's registered pass
/// (`fact_vector_pass_is_current`); `close` drops the entry, so once the
/// estate closes the thread finds no current pass at its next page and ends,
/// even when the same estate has been reopened meanwhile. `between_pages`
/// is handed to every walk (see `run_fact_vector_pass`); the thread passes
/// a no-op.
pub(super) fn drive_fact_vector_pass(
    coord_arc: &std::sync::Arc<std::sync::Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    now: i64,
    serial: u64,
    between_pages: &dyn Fn(FactPassPage),
) {
    loop {
        match run_fact_vector_pass(coord_arc, handle, now, Some(serial), between_pages) {
            Ok(n) if n > 0 => eprintln!("import: {n} facts given their span vectors"),
            Ok(_) => {}
            Err(e) => eprintln!("import: fact vector pass failed: {e}"),
        }
        let rerun = coord_arc
            .lock()
            .map(|coord| coord.fact_vector_pass_should_rerun(handle, serial))
            .unwrap_or(false);
        if !rerun {
            break;
        }
    }
}
