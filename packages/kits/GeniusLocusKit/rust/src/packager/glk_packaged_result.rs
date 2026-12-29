// packager/glk_packaged_result.rs — the complete post-recall, pre-presentation
// output.

use super::{GLKAnswerBlock, GLKResponseLevel};
use crate::recall::RecallHit;

/// The complete post-recall, pre-presentation output.
///
/// Note: `GLKPackagedResult` does not derive `PartialEq` because `RecallHit`
/// does not implement `PartialEq`. Compare `level` and `answer_block` directly
/// in tests; compare `rows` lengths or ids.
#[derive(Debug, Clone)]
pub struct GLKPackagedResult {
    /// Which response level the packager selected.
    pub level: GLKResponseLevel,
    /// Answer block. Some when level is L0AnswerOnly or L1Full, None when RowsOnly.
    pub answer_block: Option<GLKAnswerBlock>,
    /// Result rows for the ARIA presentation layer (empty for L0AnswerOnly).
    pub rows: Vec<RecallHit>,
    /// Total candidate count before cliff cutoff (for the "found N memory(s)" header).
    pub total_count: usize,
}
