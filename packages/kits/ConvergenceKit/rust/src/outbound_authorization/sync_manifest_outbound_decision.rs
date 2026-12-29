use persistence_kit::observer::{StorageEvent, TableChange};
use crate::SyncManifest;
use super::outbound_decision::OutboundDecision;

impl SyncManifest {
    /// Decide what the observer does with `change`: send it (a denied update
    /// becomes the retraction delete), withhold it (a denied insert), or
    /// withhold it because the authorizer failed. Never errors.
    pub fn outbound_decision(&self, mut change: TableChange) -> OutboundDecision {
        if change.event == StorageEvent::Delete {
            return OutboundDecision::Send(change);
        }
        let Some(authorizer) = &self.outbound_authorizer else {
            return OutboundDecision::Send(change);
        };
        let decision = match change.values.as_ref() {
            Some(values) => authorizer.permits_outbound(&change.table, values),
            None => Ok(false),
        };
        match decision {
            Ok(true) => OutboundDecision::Send(change),
            Ok(false) if change.event == StorageEvent::Insert => OutboundDecision::Withhold,
            Ok(false) => {
                change.event = StorageEvent::Delete;
                change.values = None;
                change.changed_columns = None;
                OutboundDecision::Send(change)
            }
            Err(e) => OutboundDecision::WithholdAfterError(e),
        }
    }
}
