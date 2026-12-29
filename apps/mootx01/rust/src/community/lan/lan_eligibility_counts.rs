//! `lan_eligibility_counts`: the capture ledger's eligible and ineligible
//! record counts.

use std::path::Path;

use super::is_lan_eligible::is_lan_eligible;
use super::lan_constants::CAPTURE_LEDGER_FILE;
use super::read_lan_ledger::read_lan_ledger;

/// `(eligible, ineligible)` over `capture-ledger.json` in `layout_dir`, read
/// at each call; `(0, 0)` when the ledger is absent or does not decode.
pub fn lan_eligibility_counts(layout_dir: &Path) -> (usize, usize) {
    let ledger = read_lan_ledger(&layout_dir.join(CAPTURE_LEDGER_FILE));
    let eligible = ledger.values().filter(|entry| is_lan_eligible(entry)).count();
    (eligible, ledger.len() - eligible)
}
