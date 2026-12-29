use super::RetrainBasisReason;
use crate::coordinator::DerivedRebuildSpanToken;

pub(crate) struct YieldedRetrain {
    pub(super) span: DerivedRebuildSpanToken,
    pub(super) reason: RetrainBasisReason,
}
