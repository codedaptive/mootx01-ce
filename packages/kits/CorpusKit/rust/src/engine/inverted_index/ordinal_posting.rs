// ordinal_posting.rs: `OrdinalPosting`, one posting inside the index by item ordinal.

use super::item_ordinal::ItemOrdinal;

#[derive(Debug, Clone, Copy)]
pub(crate) struct OrdinalPosting {
    pub(crate) ordinal: ItemOrdinal,
    pub(crate) impact: i32,
}
