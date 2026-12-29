/// The lost-concept set for one plan: the union of `dropped` and
/// `not_found`, de-duplicated and sorted for a deterministic result.
pub fn lost_concepts(dropped: &[String], not_found: &[String]) -> Vec<String> {
    let mut set: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for d in dropped {
        set.insert(d.clone());
    }
    for n in not_found {
        set.insert(n.clone());
    }
    set.into_iter().collect()
}
