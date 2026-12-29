/// The distinct, non-empty parent node ids among `ids`, sorted ascending.
/// `None` and `""` entries are dropped.
pub(crate) fn distinct_parent_ids<'a, I>(ids: I) -> Vec<String>
where
    I: IntoIterator<Item = Option<&'a str>>,
{
    let mut out: Vec<String> = ids
        .into_iter()
        .flatten()
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect();
    out.sort();
    out.dedup();
    out
}
