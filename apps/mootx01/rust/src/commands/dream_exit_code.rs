//! commands/dream_exit_code.rs — what `mootx01 dream` exits with: 0 when the run returned Ok, whether or not a cycle
//! ran; 1 for any `DreamRunError` from the AriaMcpKit runner (estate open, the after-open step (manifest refresh), a closed estate, coordinator lock,
//! fact-extraction preference read, a refused duty stamp, lattice scorer activation, lattice-score duty), so a duty
//! refusal exits 1 as in Swift.

use aria_mcp::dream_runner::{DreamRunError, DreamRunResult};

use crate::exit;

/// The exit code for the dreaming cycle's `result`.
pub(crate) fn dream_exit_code(result: &Result<DreamRunResult, DreamRunError>) -> u8 {
    match result {
        Ok(_) => exit::OK,
        Err(_) => exit::FAILURE,
    }
}

#[cfg(test)]
#[path = "dream_exit_code_tests.rs"]
mod tests;
