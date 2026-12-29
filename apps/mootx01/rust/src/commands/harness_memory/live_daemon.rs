/// Production implementation: delegates to `core::daemon_client`.
///
/// Use for ingest, restore, enable, and disable — paths where the 3600s read
/// timeout in `daemon_client::post_frame` is intentional (long lens/synthesis
/// calls can legitimately take minutes).
pub struct LiveDaemon;
