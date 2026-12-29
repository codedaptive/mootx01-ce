// sortable_hlc: an HLC as a job file name's sortable prefix (SPEC I-4, C-7).

use super::HLC;

pub fn sortable_hlc(hlc: &HLC) -> String {
    let unsigned = hlc.node_id as u32;
    format!(
        "{:016}-{:08}-{:010}",
        hlc.physical_time, hlc.logical_count, unsigned
    )
}
