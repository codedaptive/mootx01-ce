/// True when `raw` is one of `set`. The raw-side form of [`membership`](super::membership).
pub(crate) fn contains(raw: i64, set: &[i64]) -> bool {
    set.contains(&raw)
}
