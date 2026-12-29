//! commands/drain_mootai_absent_line.rs — the one stderr line `drain` prints
//! when no mootai child can start (MOOTX01_CLI_SPEC): drain still runs, but
//! recall compression stays off and the lattice-score and fact-extraction
//! lanes stay owed. The wording is Swift's (DrainMootAIAbsence.swift), for parity.

use std::path::PathBuf;

use model_runtime_kit::mootai_child::{MootAIChild, MootAIChildLimits};

/// The line `drain` prints when no executable mootai sits beside the current
/// executable, or `None` when one does. `current_exe` is the answer of
/// `std::env::current_exe()`; an error there also means no mootai is found.
pub(crate) fn drain_mootai_absent_line(current_exe: std::io::Result<PathBuf>) -> Option<String> {
    let Ok(exe) = current_exe else {
        return Some("mootx01 drain: could not resolve the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed".to_string());
    };
    // `MootAIChild::new` is ModelRuntimeKit's public executable-file check:
    // it refuses a path that is not an executable file and starts no process
    // (the child launches on the first request), so the child dropped here
    // leaves nothing running.
    let mootai = moot_product_identity::installed_share::mootai_executable(&exe);
    if MootAIChild::new(mootai, vec!["serve".into()], MootAIChildLimits::default(), None).is_ok() {
        return None;
    }
    Some("mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed".to_string())
}

#[cfg(test)]
#[path = "drain_mootai_absent_line_tests.rs"]
mod tests;
