// withdraw_frame.rs: the withdraw verb's frame.

use super::RowId;

/// Withdraw frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WithdrawFrame {
    pub row_id: RowId,
    pub reason: Option<String>,
}
