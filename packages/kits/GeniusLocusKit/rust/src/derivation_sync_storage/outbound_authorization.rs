// derivation_sync_storage/outbound_authorization.rs — the DerivationSyncStorage outbound authorizer: a
// derived row passes only when every stored copy of its source does.

use super::sync_helpers::failure;
use super::{source_drawers, source_eligible, DerivationSyncStorage, DERIVED_TABLES};
use convergence_kit::outbound_authorization::OutboundSyncAuthorizing;
use convergence_kit::types::SyncResult;
use persistence_kit::*;
use std::collections::BTreeMap;

impl OutboundSyncAuthorizing for DerivationSyncStorage {
    fn permits_outbound(&self, table: &str, values: &BTreeMap<String,TypedValue>) -> SyncResult<bool> {
        self.permits_using(self.inner.base.row_store().as_ref(),table,values)
    }
}
impl DerivationSyncStorage {
    pub(super) fn permits_using(&self, rows: &dyn RowStore, table: &str, values: &BTreeMap<String,TypedValue>) -> SyncResult<bool> {
        if table != "drawers" && !DERIVED_TABLES.contains(&table) { return Ok(true) }
        let Some(id) = self.source_id(rows,table,values).map_err(failure)? else { return Ok(false) };
        let drawers = source_drawers::source_drawers(rows,&id).map_err(failure)?;
        // Both spellings of one id can be stored, one copy refused: every copy must pass,
        // or the row fails closed.
        if drawers.is_empty() || !drawers.iter().all(source_eligible::source_eligible) { return Ok(false) }
        (self.inner.access)(&id,&drawers[0])
    }
}
