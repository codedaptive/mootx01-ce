//! One side of a failed table-complete comparison as text.

use crate::quoted_for_display;

/// One side of a failed table-complete comparison, with the tables that differ
/// from `other` singled out so the error names the divergence instead of
/// dumping two full maps. The names come out in raw byte order, and each is
/// quoted for display as it is written (R-67): sorting the quoted or escaped
/// text would reorder them, and a bare name with a space or `=` could pose as
/// two entries.
pub fn table_counts_description(
    counts: &std::collections::BTreeMap<String, i64>,
    other: &std::collections::BTreeMap<String, i64>,
) -> String {
    let mut parts: Vec<String> = counts
        .iter()
        .filter(|(name, n)| other.get(*name) != Some(n))
        .map(|(name, n)| format!("{}={n}", quoted_for_display(name)))
        .collect();
    parts.extend(
        other
            .keys()
            .filter(|name| !counts.contains_key(*name))
            .map(|name| format!("{}=absent", quoted_for_display(name))),
    );
    if parts.is_empty() {
        format!("{} tables, all matching", counts.len())
    } else {
        format!("{} tables; differing: {}", counts.len(), parts.join(" "))
    }
}
