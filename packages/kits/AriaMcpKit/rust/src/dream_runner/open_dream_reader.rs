//! `open_dream_reader`: build one REM cycle's estate reader, sorting a build
//! error into the one that ends the dream run and the ones that skip the cycle.

use genius_locus_kit::{EstateCoordinator, EstateHandle, VerbDispatchError};
use neuron_kit::rem_cycle_table::RemCycleKind;
use neuron_kit::EstateDreamingReader;

use super::DreamRunError;

/// Build the `cycle` reader over the locked coordinator for the recall window
/// `since`..`now`.
///
/// Returns `Ok(None)` when the build fails for any reason other than a closed
/// estate: Swift's `runDreamStage` warning line (DreamCommand+DreamStage.swift:32)
/// is printed and the caller skips that cycle.
///
/// # Errors
///
/// `EstateNotOpen` with the step "dreaming cycle" when the estate is not open.
///
/// Under `test-seams` a fault parked for `cycle` by
/// `set_dream_reader_fault_for_testing` is taken first and stands in for the
/// build's error; the estate is not read.
pub(super) fn open_dream_reader<'a>(
    #[cfg_attr(not(feature = "test-seams"), allow(unused_variables))] cycle: RemCycleKind,
    coord: &'a EstateCoordinator,
    handle: &EstateHandle,
    since: &str,
    now: &str,
    now_epoch_secs: f64,
) -> Result<Option<EstateDreamingReader<'a>>, DreamRunError> {
    #[cfg(feature = "test-seams")]
    let fault = super::take_dream_reader_fault_for_testing(cycle);
    #[cfg(not(feature = "test-seams"))]
    let fault: Option<VerbDispatchError> = None;
    let built = match fault {
        Some(error) => Err(error),
        None => EstateDreamingReader::new(coord, handle, since, now, now_epoch_secs),
    };
    match built {
        Ok(reader) => Ok(Some(reader)),
        Err(VerbDispatchError::EstateNotOpen { estate_uuid }) => {
            Err(DreamRunError::EstateNotOpen { estate_uuid, step: "dreaming cycle" })
        }
        Err(e) => {
            eprintln!("mootx01 dream warning: dreaming cycle error: {e:?} — continuing");
            Ok(None)
        }
    }
}
