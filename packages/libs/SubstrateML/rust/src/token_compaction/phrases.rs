// token_compaction/phrases.rs
//
// `PHRASES`: Multi-word rewrites (rule 3), longest match first at each position.

/// Multi-word rewrites (rule 3), longest match first at each position.
/// MUST stay identical across implementations.
pub(super) const PHRASES: &[(&[&str], &[&str])] = &[
    (&["due", "to", "the", "fact", "that"], &["because"]),
    (&["at", "this", "point", "in", "time"], &["now"]),
    (&["in", "the", "event", "that"], &["if"]),
    (&["as", "a", "result", "of"], &["because", "of"]),
    (&["with", "regard", "to"], &["regarding"]),
    (&["in", "order", "to"], &["to"]),
    (&["make", "sure", "to"], &[]),
    (&["has", "been"], &[]),
    (&["have", "been"], &[]),
    (&["had", "been"], &[]),
    (&["kind", "of"], &[]),
    (&["sort", "of"], &[]),
    (&["of", "course"], &[]),
];
