//! `start_reindex_signalling`: `start_reindex` with a start signal.
use crate::estate_registry::OpenEstate;

use super::reindex_launch::ReindexLaunch;
use super::run_reindex_responsive_signalling::run_reindex_responsive_signalling;

pub fn start_reindex_signalling(open: &OpenEstate, now: i64,
    first_enqueued: Option<std::sync::mpsc::Sender<()>>) -> Result<ReindexLaunch, String> {
    let bg_coord = std::sync::Arc::clone(&open.coord);
    let bg_handle = open.handle;
    // moot_rebuild_status span: opened BEFORE the worker thread spawns so the
    // status never reads idle in the scheduling gap between "reindex started"
    // and the backfill actually running; closed by the thread on every exit
    // path.
    let span = bg_coord.lock().unwrap().open_derived_rebuild_span(&bg_handle);
    let span_coord = std::sync::Arc::clone(&bg_coord);
    let spawned = std::thread::Builder::new()
        .name("reindex-backfill".into())
        .spawn(move || {
            match run_reindex_responsive_signalling(&bg_coord, &bg_handle, now, true, first_enqueued, None) {
                Ok(n) => eprintln!(
                    "reindex: background backfill complete — {n} drawers indexed to full coverage"
                ),
                Err(e) => eprintln!("reindex: background backfill failed: {e}"),
            }
            // The token names this open of the estate: when it was closed
            // (and perhaps reopened) while the backfill ran, this close is
            // ignored and the new open's spans keep their count.
            bg_coord.lock().unwrap().close_derived_rebuild_span(&bg_handle, span);
        });
    if let Err(e) = spawned {
        // Nothing will close the span the worker was to own.
        eprintln!("reindex: background backfill could not start: {e}");
        // A poisoned coordinator mutex skips this close and leaves the span
        // open until the process exits. Nothing else can close it: no
        // AriaMcpKit path closes an estate (the coordinator and its spans
        // live as long as the serving process), and a close would have to
        // take the same poisoned lock. Accepted: a poisoned mutex means a
        // thread panicked holding the coordinator, every `.lock().unwrap()`
        // on it now panics, and the rebuild status read maps the poison to
        // an error before it reaches the span, so the open span is never
        // reported.
        if let Ok(coord) = span_coord.lock() {
            coord.close_derived_rebuild_span(&open.handle, span);
        }
    }
    Ok(ReindexLaunch::Running)
}
