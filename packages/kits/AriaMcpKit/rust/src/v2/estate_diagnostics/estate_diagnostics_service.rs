/// Direct typed diagnostics service. Selected-surface wiring owns envelope
/// projection and advertisement; this boundary owns strict request identity,
/// access revalidation, and public aggregate filtering.
pub struct EstateDiagnosticsService<P> {
    pub(super) authority: P,
}
