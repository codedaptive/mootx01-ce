// codechi:test zit
use aria_mcp::interface_tools::{queue_unqueued_encode_owed, ReindexSweepError};

use crate::dream_refusal_support::{open_estate, NOW};

#[test]
fn queue_unqueued_encode_owed_reports_closed_estate() {
    let (_dir, registry, _queue) = open_estate();
    let handle = registry.default.handle;
    registry.coord.lock().unwrap().close(&handle).unwrap();
    assert!(matches!(
        queue_unqueued_encode_owed(&registry.coord, &handle, NOW, None),
        Err(ReindexSweepError::EstateNotOpen { estate_uuid }) if estate_uuid == handle.estate_uuid
    ));
}
