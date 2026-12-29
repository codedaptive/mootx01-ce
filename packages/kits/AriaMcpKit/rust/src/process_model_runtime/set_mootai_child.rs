use model_runtime_kit::mootai_child::MootAIChild;
use super::mootai_child_static::MOOTAI_CHILD;

/// Install the mootai child for this process. The first call wins and a later
/// call is a no-op, as `manager()` is process-wide. A refused second child is
/// dropped without effect: a `MootAIChild` starts its process only when a model
/// loads through it.
pub fn set_mootai_child(child:MootAIChild) {
    let _=MOOTAI_CHILD.set(child);
}
