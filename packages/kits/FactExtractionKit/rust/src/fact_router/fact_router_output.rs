use super::FactRoutedTemplate;
use std::collections::BTreeMap;

/// One record's routing in one group. Swift: `FactRouterOutput`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactRouterOutput {
    /// Every scored template's bin before the ceiling; `None` = not a candidate.
    pub bins: BTreeMap<String, Option<u8>>,
    /// Bin 1, then 2, then 3, each by `sort` descending, ties by template
    /// index, cut at the ceiling. Fewer candidates send fewer.
    pub send: Vec<FactRoutedTemplate>,
    /// The templates sent per bin (index 0 = bin 1), bit i = template i.
    pub bitmaps: [i64; 3],
}
