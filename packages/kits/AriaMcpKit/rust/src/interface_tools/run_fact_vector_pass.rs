//! `run_fact_vector_pass`: the paged fact pass of the reindex and the import tails.
use super::fact_pass_page::FactPassPage;
use super::reindex_sweep_error::ReindexSweepError;

/// The fact pass of the reindex and the import tails, paged so the
/// coordinator lock is never held across the whole fact debt: the lock is
/// taken once to load the span encoder if the estate is provisioned for one,
/// once per `encoder_batch` page of retired holders, and once per
/// `encoder_batch` page of owed facts, and released between pages, as the
/// drawer pass leaves the lock free while its queue drains. Each page cursor
/// walks its set once in id order; a holder whose delete fails or a fact
/// whose encode fails stays in its set for the span-encode duty and does not
/// hold back the ones behind it. Every retired holder and every owed fact is
/// read. Returns the number of facts whose vectors were
/// written. A handle that is not open (closed, never opened, mid-close) is
/// `ReindexSweepError::EstateNotOpen` from the first call that meets it;
/// every other failure is `ReindexSweepError::Failed` with its text. Same
/// steps as `EstateCoordinator::encode_owed_fact_vectors`, which runs them
/// under one borrow.
///
/// `pass_serial` names the background pass running this walk
/// (`spawn_fact_vector_pass`), `None` for the reindex tail. With a serial,
/// the walk checks under the lock, before the encoder load and before every
/// page, that the serial is still the estate's registered pass
/// (`fact_vector_pass_is_current`), and ends there with what it has written
/// when it is not: `close` drops the entry, so a pass that outlives a close
/// never walks a reopened estate's debt beside that estate's own pass.
///
/// `between_pages` runs after every page that has a page after it, with the
/// coordinator lock released and before the next page's check, naming the
/// walk the finished page belonged to. Production callers pass a no-op; a
/// test uses it to close the estate or end the pass between two pages.
pub(super) fn run_fact_vector_pass(
    coord_arc: &std::sync::Arc<std::sync::Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    now: i64,
    pass_serial: Option<u64>,
    between_pages: &dyn Fn(FactPassPage),
) -> Result<usize, ReindexSweepError> {
    let lock = || {
        coord_arc
            .lock()
            .map_err(|_| ReindexSweepError::Failed("fact vector pass: coordinator lock poisoned".to_string()))
    };
    let current = |coord: &genius_locus_kit::coordinator::EstateCoordinator| {
        pass_serial.map_or(true, |serial| coord.fact_vector_pass_is_current(handle, serial))
    };
    {
        let mut coord = lock()?;
        if !current(&coord) {
            return Ok(0);
        }
        coord
            .prepare_fact_vector_pass(handle)
            .map_err(|e| ReindexSweepError::from_glk("fact vector pass: encoder load failed", e))?;
    }
    let mut sweep_cursor: Option<String> = None;
    loop {
        let page = {
            let coord = lock()?;
            if !current(&coord) {
                return Ok(0);
            }
            coord
                .sweep_retired_fact_vector_page(handle, sweep_cursor.as_deref())
                .map_err(|e| ReindexSweepError::from_glk("fact vector pass: retired-fact sweep failed", e))?
        };
        match page.next_cursor {
            Some(next) => sweep_cursor = Some(next),
            None => break,
        }
        between_pages(FactPassPage::Sweep);
    }
    let mut encoded = 0usize;
    let mut cursor: Option<String> = None;
    'pass: loop {
        let page = {
            let coord = match lock() {
                Ok(coord) => coord,
                Err(error) => break 'pass Err(error),
            };
            if !current(&coord) {
                break 'pass Ok(encoded);
            }
            match coord.encode_owed_fact_vector_page(handle, cursor.as_deref(), now) {
                Ok(page) => page,
                Err(e) => break 'pass Err(ReindexSweepError::from_glk("fact vector pass: page failed", e)),
            }
        };
        encoded += page.encoded;
        match page.next_cursor {
            Some(next) => cursor = Some(next),
            None => break 'pass Ok(encoded),
        }
        between_pages(FactPassPage::Encode);
    }
}
