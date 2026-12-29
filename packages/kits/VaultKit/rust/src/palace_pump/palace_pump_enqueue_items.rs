// --- Four-noun pump (drawer / tunnel / KG fact / diary) ---
//
// The canonical path: the caller (the operator driver's reader) injects the
// full `Vec<PalaceItem>` noun stream, and the pump writes each through the
// per-noun mapping, verifies it by the noun's read tool, and checkpoints it.
// The drift gate covers all four write tools and their read tools, and runs first.

use super::{CheckpointQueue, PalaceItemJobPayload, PalacePump, PalacePumpError};
use crate::palace_pump_mapping;

impl PalacePump {
    /// Enqueue every [`PalaceItem`] as a checkpoint job whose payload is the
    /// fully-built MemPalace call (tool + native args, envelope folded in) plus
    /// the noun and source id needed to verify. Returns the number enqueued.
    ///
    /// [`PalaceItem`]: crate::palace_item::PalaceItem
    pub fn enqueue_items(
        &self,
        queue: &mut CheckpointQueue,
        items: &[crate::palace_item::PalaceItem],
    ) -> Result<usize, PalacePumpError> {
        let mut count = 0;
        for item in items {
            let call = palace_pump_mapping::call(item)
                .map_err(|e| PalacePumpError::Mapping(e.to_string()))?;
            queue.send_item(&PalaceItemJobPayload {
                noun: item.noun,
                source_id: item.source_id.clone(),
                body: item.body.clone(),
                call,
            })?;
            count += 1;
        }
        Ok(count)
    }
}
