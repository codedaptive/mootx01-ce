/// Narrative-frame prefixes (lowercased comparison). Kept SHORT and
/// unambiguous — this is a lint, not a language model.
/// The list must match the other port's exactly, in the same order, so verdicts agree.
pub const NARRATIVE_FRAME_PREFIXES: [&str; 6] = [
    "this memory ",
    "this is a ",
    "a note about ",
    "note: ",
    "a memory about ",
    "the user said ",
];
