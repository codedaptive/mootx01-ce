// brain/scheduler/api/emission_class_tags.rs — the ordered emission-class vocabulary.

/// The canonical ordered vocabulary of emission classes, checked by the
/// conformance gate.
pub const EMISSION_CLASS_TAGS: [&str; 4] =
    ["propose", "associate", "mutate_candidate", "diagnostic"];
