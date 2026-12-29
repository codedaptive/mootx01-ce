use super::duration;
use std::time::Duration;

#[test]
fn duration_reads_the_receipt_hold_vectors() {
    for (input, expected) in [
        (None, None),
        (Some(""), None),
        (Some("0"), None),
        (Some("0.0"), None),
        (Some("1"), Some(Duration::new(1, 0))),
        (Some("1.5"), Some(Duration::new(1, 500_000_000))),
        (Some("600"), Some(Duration::new(600, 0))),
        (Some("600.0"), Some(Duration::new(600, 0))),
        (Some("600.000"), Some(Duration::new(600, 0))),
        (Some("600.000001"), None),
        (Some("600.0000000000000000001"), None),
        (Some("601"), None),
        (Some("-1"), None),
        (Some("+1"), None),
        (Some("1e2"), None),
        (Some(" 1"), None),
        (Some("1 "), None),
        (Some("inf"), None),
        (Some("nan"), None),
        (Some("0x10"), None),
        (Some("abc"), None),
        (Some("1."), None),
        (Some(".5"), None),
        (Some("\u{FF11}"), None),
        (Some("0.0000000001"), None),
        (Some("007"), Some(Duration::new(7, 0))),
        (Some("0.000000001"), Some(Duration::new(0, 1))),
        (Some("1.9999999999"), Some(Duration::new(1, 999_999_999))),
        (Some("599.999999999"), Some(Duration::new(599, 999_999_999))),
        (Some("0000000000000000000000600"), Some(Duration::new(600, 0))),
        (Some("99999999999999999999999"), None),
        (Some("1.5.5"), None),
        (Some("1,5"), None),
    ] {
        assert_eq!(duration(input), expected, "input {input:?}");
    }
}
