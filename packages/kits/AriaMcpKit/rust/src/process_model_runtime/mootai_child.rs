use model_runtime_kit::mootai_child::MootAIChild;
use super::mootai_child_static::MOOTAI_CHILD;

/// The mootai child the process routes through, or `None` when none is installed
/// (no mootai beside the binary, or a build that ships none).
pub fn mootai_child()->Option<MootAIChild> {
    MOOTAI_CHILD.get().cloned()
}
