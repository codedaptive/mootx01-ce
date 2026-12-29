//! The pure half of `estate_node_tree`: tallies in, tree out. Twin of Swift
//! `EstateNodeTreeAssembler`. Each symbol sits in its own file under
//! estate_node_tree_assembler/. Tested by estate_node_tree_assembler_tests.rs, and by
//! tally_add_tests.rs and assemble_tests.rs beside their files.

mod tally;
mod tally_add;
mod assembler_chest;
mod assembler_room;
mod assembler_wing;
mod assemble;

pub(super) use tally::Tally;
pub(super) use assembler_chest::AssemblerChest;
pub(super) use assembler_room::AssemblerRoom;
pub(super) use assembler_wing::AssemblerWing;
pub(super) use assemble::assemble;

#[cfg(test)]
#[path = "estate_node_tree_assembler_tests.rs"]
mod tests;
