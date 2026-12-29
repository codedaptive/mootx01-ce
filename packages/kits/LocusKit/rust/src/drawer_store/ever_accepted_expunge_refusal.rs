/// The refusal reason `expunge_gated` carries in
/// `LocusKitError::DisciplineViolation` when the target drawer was ever
/// accepted (LOCUSKIT_SPEC § S-3 protects the row). Public so the
/// GeniusLocusKit remap can recognise the refusal, comparing the reason whole,
/// and hand it on as the typed `VerbError::EverAcceptedRefused`. The string is
/// identical to Swift `DrawerStore.everAcceptedExpungeRefusal`, so both ports refuse
/// with the same reason.
pub const EVER_ACCEPTED_EXPUNGE_REFUSAL: &str = "S-3: a drawer that was ever accepted is never expunged";
