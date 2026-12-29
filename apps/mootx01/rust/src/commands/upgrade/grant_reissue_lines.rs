/// The lines the matrix step prints for grants the 1.16 -> 1.17 hop could not
/// convert: one warning line per id in order, then one line telling the owner what
/// to do. Empty when `ids` is empty. A grant left in neither wire form fails closed
/// at read, so this report is the only place the owner learns which grants to
/// re-issue. The text is the same as the Swift upgrade command's
/// `grantReissueLines`.
pub(super) fn grant_reissue_lines(ids: &[String]) -> Vec<String> {
    if ids.is_empty() { return Vec::new(); }
    let mut lines: Vec<String> = ids.iter()
        .map(|id| format!("  ⚠ grant {id} was not converted to the 1.17 grant format and is refused until re-issued"))
        .collect();
    lines.push("  ⚠ re-issue each grant listed above: issue a new grant with the same scope and lifetime to the same holder".to_string());
    lines
}
