use super::*;

/// Rewind `handle`'s derivation acceptance cursor through `coordinator`
/// (`EstateCoordinator::rewind_derivation_acceptance`); `true` when a cursor
/// was there to remove. That owner API returns an opaque `String`, so its
/// error is owner text labelled with the crate and function (S-134).
pub(super) fn rewind_derivation_acceptance(coordinator: &genius_locus_kit::EstateCoordinator,
                                handle: &genius_locus_kit::EstateHandle) -> Result<bool, StepCause> {
    coordinator.rewind_derivation_acceptance(handle)
        .map_err(|text| StepCause::owner_text("GeniusLocusKit EstateCoordinator::rewind_derivation_acceptance", text))
}
