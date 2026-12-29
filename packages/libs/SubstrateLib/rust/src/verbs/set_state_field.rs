pub(super) fn set_state_field(bitmap: i64, raw: u8) -> i64 {
    let cleared = bitmap & !0x3Fi64;
    cleared | (raw as i64)
}
