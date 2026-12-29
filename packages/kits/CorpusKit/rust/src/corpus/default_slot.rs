// default_slot.rs: `Corpus::default_slot`, the default provider slot.

use super::*;

impl Corpus {
    /// The DEFAULT signal's slot, `slots[0]`. The single-signal entry points read
    /// through this. `slots` is never empty (every constructor builds at least one
    /// slot), so the index cannot panic.
    pub(super) fn default_slot(&self) -> &ProviderSlot {
        &self.slots[0]
    }
}
