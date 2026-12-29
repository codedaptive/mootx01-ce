use crate::compile_ahead;
use super::{ModelCompiledEntry, ModelComputeUnit};

pub(super) fn note_missing_below(
    unit: ModelComputeUnit,
    absent: &[ModelComputeUnit],
    entry: impl Fn(ModelComputeUnit) -> ModelCompiledEntry,
) {
    unit.fallback_order().into_iter().skip(1)
        .filter(|lower| !absent.contains(lower) && entry(*lower) == ModelCompiledEntry::Missing)
        .for_each(compile_ahead::note_missing);
}
