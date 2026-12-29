// codechi:test zit
use serving_lib::trim_ows;

#[test]
fn trim_ows_strips_only_sp_and_htab() {
    let cases: [(&str, &str, &str); 8] = [
        ("SP and HTAB both ends", " \tx\t ", "x"),
        ("NBSP padding kept", "\u{00A0}x\u{00A0}", "\u{00A0}x\u{00A0}"),
        ("VT padding kept", "\u{000B}x\u{000B}", "\u{000B}x\u{000B}"),
        ("FF padding kept", "\u{000C}x\u{000C}", "\u{000C}x\u{000C}"),
        ("U+3000 padding kept", "\u{3000}x\u{3000}", "\u{3000}x\u{3000}"),
        ("CR and LF kept", "\rx\n", "\rx\n"),
        ("inner SP kept", "a b", "a b"),
        ("empty", "", ""),
    ];
    for (row, input, expected) in cases {
        assert_eq!(trim_ows(input), expected, "row: {row}");
    }
}
