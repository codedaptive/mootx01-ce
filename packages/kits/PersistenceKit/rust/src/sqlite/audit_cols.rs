//! The audit table's columns, in bind order.

use super::*;

pub(super) const AUDIT_COLS: &str = r#""event_id","hlc","physical_time","logical_count","node_id","estate_uuid","row_id","verb","before_adj","before_op","before_pv","after_adj","after_op","after_pv","before_udc","after_udc","before_qid","after_qid","actor","reason""#;
