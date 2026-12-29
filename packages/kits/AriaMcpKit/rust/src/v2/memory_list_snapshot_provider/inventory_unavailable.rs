//! The one refusal every failed capture, decode or check of the inventory
//! returns.

use crate::v2::memory_list::MemoryListError;

pub(super) fn inventory_unavailable() -> MemoryListError {
    MemoryListError::operational(
        "inventory_unavailable",
        "The complete authorized memory inventory is unavailable.",
        true,
    )
}
