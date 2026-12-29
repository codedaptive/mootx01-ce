pub(super) fn logging_switched_off(mode: Option<&str>) -> bool {
    mode.is_some_and(|value| value.eq_ignore_ascii_case("disable") || value.eq_ignore_ascii_case("off"))
}
