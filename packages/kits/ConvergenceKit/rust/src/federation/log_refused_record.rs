use super::*;

/// One log line per refused inbound record (CONVERGENCEKIT_SPEC B-18): the
/// table, the row key and a fixed reason, never a column value or the
/// underlying error text. The table is named only when this device's manifest
/// declares it; any other name arrived from the peer and is written as
/// `<unknown len=N>`, so a peer cannot put a newline or forged text in the log.
/// The key is the record's parsed UUID. The crate carries no logging
/// dependency, so the line goes to stderr in the `[federation]` style the rest
/// of this engine uses.
pub(super) fn log_refused_record(record: &SyncRecord, manifest: &SyncManifest, reason: &str) {
    let table = if manifest.table_named(&record.table).is_some() {
        record.table.clone()
    } else {
        format!("<unknown len={}>", record.table.chars().count())
    };
    let line = format!("[federation] refused inbound record: table={table} key={} ({reason})", record.row_key);
    #[cfg(test)]
    refusal_log_tests::LINES.with(|lines| lines.borrow_mut().push(line.clone()));
    eprintln!("{line}");
}
