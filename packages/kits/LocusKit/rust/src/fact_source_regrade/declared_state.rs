use super::*;

/// The declared state of an adjective: the `RowState` its state field (bits
/// 0-5) names, or `None` when that field holds a raw no `RowState` names (4-15,
/// 20-31 and 34-63). Bits above the state field are ignored. A caller that gets
/// `None` refuses the row. It does not read the row as `Active`, so an
/// undeclared state cannot pass a check written for a declared one.
pub(crate) fn declared_state(adjective: i64) -> Option<RowState> {
    RowState::from_raw((adjective & STATE_FIELD) as u8)
}
