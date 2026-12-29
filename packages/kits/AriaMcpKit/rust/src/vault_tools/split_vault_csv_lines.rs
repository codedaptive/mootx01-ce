/// RFC-4180 CSV line splitter. Normalises CRLF and bare CR line endings
/// and drops blank lines (same normalisation as `split_csv_lines` in
/// `dataset_tools.rs`).
pub(super) fn split_vault_csv_lines(content: &str) -> Vec<String> {
    let normalised = content.replace("\r\n", "\n").replace('\r', "\n");
    normalised
        .split('\n')
        .filter(|l| !l.trim().is_empty())
        .map(|s| s.to_string())
        .collect()
}
