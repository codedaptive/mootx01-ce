/// The ids the router and the finder package name (template, variant, group
/// and seed directory names): one or more of `a`-`z`, `0`-`9` and `_`,
/// checked byte by byte. Swift: `FactRouterID.valid`.
pub fn is_router_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
