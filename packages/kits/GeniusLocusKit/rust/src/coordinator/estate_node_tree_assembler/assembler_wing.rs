// Tests: none of its own; this file holds data only (a plain struct, no behaviour), so S-537
// item 2 needs no test file.

use super::assembler_room::AssemblerRoom;

pub(in crate::coordinator) struct AssemblerWing {
    pub id: String,
    pub name: String,
    pub rooms: Vec<AssemblerRoom>,
}
