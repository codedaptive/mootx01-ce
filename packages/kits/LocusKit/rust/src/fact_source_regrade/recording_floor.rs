use super::*;

/// `operational` with the floor recorded as `access`'s access fields (bits
/// 6-23; every other bit of `access` ignored, secret and public recorded
/// private, [`without_i22`]): bit 17 set, bits 18-35 replaced and bit 36 set
/// (the floor is per field, [`KGFact::ACCESS_FLOOR_PER_FIELD_FLAG`]). Every
/// other bit kept.
pub fn recording_floor(operational: i64, access: i64) -> i64 {
    (operational & !KGFact::ACCESS_FLOOR_MASK)
        | KGFact::ACCESS_FLOOR_RECORDED_FLAG
        | KGFact::ACCESS_FLOOR_PER_FIELD_FLAG
        | ((without_i22(access) & ACCESS_MASK) << KGFact::ACCESS_FLOOR_SHIFT)
}
