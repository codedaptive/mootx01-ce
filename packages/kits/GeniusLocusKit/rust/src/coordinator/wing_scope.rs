//! `wing_scope`: The first wing a filter chain names (`InWing`, at any depth), or None.

/// The first wing a filter chain names (`InWing`, at any depth), or None.
pub(super) fn wing_scope(chain: &[locus_kit::filter::Filter]) -> Option<String> {
    use locus_kit::filter::Filter;
    for f in chain {
        match f {
            Filter::InWing(wing) => return Some(wing.clone()),
            Filter::All(inner) | Filter::Any(inner) => {
                if let Some(w) = wing_scope(inner) { return Some(w); }
            }
            _ => {}
        }
    }
    None
}
