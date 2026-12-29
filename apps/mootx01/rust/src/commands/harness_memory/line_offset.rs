/// Byte offset of line `index` within `text` when `text` is split on `\n`.
pub(super) fn line_offset(text: &str, index: usize) -> usize {
    text.split('\n').take(index).map(|l| l.len() + 1).sum()
}
