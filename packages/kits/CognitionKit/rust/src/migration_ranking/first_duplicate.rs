/// The first value that appears more than once in `names`, scanning in
/// order, or `None` when every value is unique.
pub fn first_duplicate(names: &[String]) -> Option<String> {
    let mut seen = std::collections::HashSet::new();
    for name in names {
        if !seen.insert(name) {
            return Some(name.clone());
        }
    }
    None
}
