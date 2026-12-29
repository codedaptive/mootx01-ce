// by_door_formula: the formula a by-door word selects for a door index.

use crate::recall_ranker::RecallFormula;

use super::{ReservedByDoorNibble, RECALL_FORMULA_BY_DOOR_META_KEY};

/// The formula the by-door word selects for door index `door`: `Ok(None)`
/// for nibble 0, `ALL[nibble − 1]` for 1 to 12, `Err` naming the key for 13
/// to 15.
pub fn by_door_formula(word: i64, door: usize) -> Result<Option<RecallFormula>, ReservedByDoorNibble> {
    assert!(door < 16, "door index {door} outside the word's sixteen nibbles");
    let nibble = ((word as u64) >> (4 * door as u64)) & 0xF;
    if nibble == 0 { return Ok(None); }
    match RecallFormula::ALL.get(nibble as usize - 1) {
        Some(f) => Ok(Some(*f)),
        None => Err(ReservedByDoorNibble { key: RECALL_FORMULA_BY_DOOR_META_KEY, door, value: nibble as u8 }),
    }
}
