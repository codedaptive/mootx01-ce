// Tests: none of its own; this file holds data only (a plain struct, no behaviour), so S-537
// item 2 needs no test file.

use super::assembler_chest::AssemblerChest;
use super::tally::Tally;

pub(in crate::coordinator) struct AssemblerRoom {
    pub id: String,
    pub name: String,
    /// The drawers filed on the room itself.
    pub direct: Tally,
    pub chests: Vec<AssemblerChest>,
}
