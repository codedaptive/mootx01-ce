use super::HLC;

pub(crate) fn hlc_key(hlc: &HLC) -> (i64, i32, i32) {
    (hlc.physical_time, hlc.logical_count, hlc.node_id)
}
