/// Byte length of an optional decoded column value — the honest memory
/// cost of the string this import is holding. Summed per row and charged
/// to the budget. Taken from values already decoded at the call site
/// rather than re-reading the row, so accounting costs nothing.
pub(super) fn text_bytes(value: Option<&String>) -> usize {
    value.map_or(0, |s| s.len())
}
