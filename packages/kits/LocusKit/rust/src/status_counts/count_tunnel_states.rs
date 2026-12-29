use persistence_kit::predicate::StoragePredicate;
use persistence_kit::row_store::RowStore;
use persistence_kit::types::Column;

use super::TunnelStateCounts;
use crate::error::LocusKitError;
use crate::tunnel::Tunnel;
use crate::tunnel_operational::TunnelLifecycle;

const LIFECYCLE_SHIFT: u32 = 3;
const LIFECYCLE_MASK: i64 = 0b111 << LIFECYCLE_SHIFT;
const UNDECLARED_LIFECYCLE_MASK: i64 = 0b100 << LIFECYCLE_SHIFT;

/// Count `table`'s tunnel rows by review state, six COUNT queries over
/// `operationalBitmap`, tombstoned rows included and no row decoded.
pub(crate) fn count_tunnel_states(rows: &dyn RowStore, table: &str) -> Result<TunnelStateCounts, LocusKitError> {
    let column = || Column::new(table, "operationalBitmap");
    let count = |predicate: StoragePredicate| rows.count(table, Some(&predicate)).map_err(LocusKitError::Storage);
    let flag = |mask: i64| count(StoragePredicate::BitmaskAll { column: column(), mask });
    let lifecycle = |state: TunnelLifecycle| StoragePredicate::BitwiseEq {
        column: column(),
        expected: state.raw_value() << LIFECYCLE_SHIFT,
        mask: LIFECYCLE_MASK,
    };
    Ok(TunnelStateCounts {
        retired: flag(Tunnel::IS_RETIRED_BIT)?,
        endorsed: flag(Tunnel::IS_ENDORSED_BIT)?,
        contested: flag(Tunnel::IS_CONTESTED_BIT)?,
        proposed: count(lifecycle(TunnelLifecycle::Proposed))?,
        superseded: count(lifecycle(TunnelLifecycle::Superseded))?,
        withdrawn: count(StoragePredicate::Or(vec![
            lifecycle(TunnelLifecycle::Withdrawn),
            StoragePredicate::BitmaskAll { column: column(), mask: UNDECLARED_LIFECYCLE_MASK },
        ]))?,
    })
}
