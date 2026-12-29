use super::*;

pub(super) fn discover_restore_records(daemon: &dyn DaemonHttp, port: u16) -> Result<Vec<EstateRecord>, DaemonCallError> {
    let mut records = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for rec in estate_list(daemon, port, "harness")? {
        if rec.is_superseded {
            continue;
        }
        let head = rec.location.split('/').next().unwrap_or("");
        if head != "harness" && head != "harness-import" {
            continue;
        }
        if seen.insert(rec.id.clone()) {
            records.push(rec);
        }
    }
    Ok(records)
}
