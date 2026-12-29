/// The subject length contract, in grapheme clusters: one capped sentence in
/// the AI-facing register, the bound that keeps every contact-sheet row's
/// context cost near-uniform. Counted in grapheme clusters, not Unicode scalars,
/// the unit of Swift's `String.count`; Rust's `chars()` default would differ.
pub const SUBJECT_LENGTH_CONTRACT: usize = 120;
