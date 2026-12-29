use genius_locus_kit::EstateCoordinator;

use super::V2DreamAdmission;

/// The REM-ALPHA reader over the dreaming daemon's own reward window,
/// `[now - tick_interval_ms, now]`, both bounds inclusive, at the admitted
/// instant's full millisecond. It is the window `DreamingDaemon::run_cycle`
/// reads (`since = now - tick_interval_ms`), with the default policy of a fresh
/// in-memory policy store; `run` passes the same default here and to the
/// daemon. Both bounds are in the millisecond form `recalledAt` is stored in
/// (LOCUSKIT_SPEC I-7), so a trace recalled earlier in the same second as
/// `now` is read.
pub(super) fn alpha_reader<'a>(
    coordinator: &'a EstateCoordinator,
    admission: &V2DreamAdmission,
    policy: &neuron_kit::DreamingPolicy,
) -> Result<neuron_kit::EstateDreamingReader<'a>, genius_locus_kit::VerbDispatchError> {
    let since = persistence_kit::timestamp::format_iso8601(admission.now_millis.saturating_sub(policy.tick_interval_ms));
    let now = persistence_kit::timestamp::format_iso8601(admission.now_millis);
    neuron_kit::EstateDreamingReader::new(
        coordinator,
        &admission.estate_handle,
        &since,
        &now,
        admission.now_millis as f64 / 1_000.0,
    )
}
