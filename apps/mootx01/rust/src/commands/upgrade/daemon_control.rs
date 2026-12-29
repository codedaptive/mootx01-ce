/// The daemon control seam every resident-estate quiesce goes through
/// (`mootx01 upgrade` steps).
/// `PlatformDaemon` is the production implementation; `NoDaemon` stands in
/// for a non-resident estate; tests inject a recorder so a step can be
/// shown to leave the daemon alone.
pub(crate) trait DaemonControl {
    fn is_running(&self) -> bool;
    fn stop(&self) -> bool;
    fn start(&self) -> bool;
}
