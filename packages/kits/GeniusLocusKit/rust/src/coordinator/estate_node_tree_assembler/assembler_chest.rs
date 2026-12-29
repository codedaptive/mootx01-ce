// Tests: none of its own; this file holds data only (a plain struct, no behaviour), so S-537
// item 2 needs no test file.

use super::tally::Tally;

pub(in crate::coordinator) struct AssemblerChest {
    pub id: String,
    pub tally: Tally,
}
