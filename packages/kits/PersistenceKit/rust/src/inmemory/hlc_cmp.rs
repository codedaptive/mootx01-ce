//! hlc_cmp: the total order on HLCs (physical time, logical count, node id).

use substrate_types::hlc::HLC;

pub(super) fn hlc_cmp(a: &HLC, b: &HLC) -> std::cmp::Ordering {
    a.physical_time
        .cmp(&b.physical_time)
        .then(a.logical_count.cmp(&b.logical_count))
        .then(a.node_id.cmp(&b.node_id))
}
