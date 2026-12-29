// refused_row_line: the line for a claimed PersistenceKit row the drain refused (SPEC B-6).

use super::escaped;

/// The line a PersistenceKit drain writes for a claimed row it refused.
/// `id` is the row's stored id when it is text, escaped; `None` (NULL or a
/// non-text value) prints the fixed `(id not text)`, which no escaped id can
/// equal because escaping writes `(` and space as `\u{..}`. `retired` is
/// whether the guarded retire update matched a row: false is the anomaly the
/// Swift port logs at fault level, the row left in "cur". Its one caller is
/// the PersistenceKit backend, so a build without that feature does not use it.
#[cfg_attr(not(feature = "persistencekit"), allow(dead_code))]
pub(crate) fn refused_row_line(id: Option<&str>, retired: bool) -> String {
    let shown = id.map(escaped).unwrap_or_else(|| "(id not text)".to_string());
    if retired {
        format!("drain refused job {shown}: stored row does not decode (decodingFailed); retired as done/blocked")
    } else {
        format!("drain refused job {shown}: stored row does not decode (decodingFailed); the retire matched no row, so it stays in cur")
    }
}
