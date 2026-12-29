// codechi:test zut
use super::{skipped_cell, ColumnType};

const DOES_NOT_PARSE: (&str, Option<&str>) = ("timestamp does not parse", None);

#[test]
fn skipped_cell_classification_cases() {
    let other_cases: [(Option<ColumnType>, &str, (&str, Option<&str>)); 3] = [
        (Some(ColumnType::Uuid), "not-a-uuid", ("uuid does not parse", None)),
        (Some(ColumnType::Text), "anything", ("value does not decode", None)),
        (None, "anything", ("value does not decode", None)),
    ];
    for (kit, stored_text, expected) in other_cases {
        assert_eq!(skipped_cell(kit, stored_text), expected, "{stored_text}");
    }

    let timestamp_cases: [(&str, bool); 21] = [
        ("garbage", false),
        ("2026/06/12", false),
        ("+", false),
        ("+58432-12-25T03:04:25.000Z", true),
        ("-0001-01-01T00:00:00.000Z", true),
        ("-00010-01-01T00:00:00.000Z", true),
        ("-0000-01-01T00:00:00Z", true),
        ("+10000-02-29T00:00:00Z", true),
        ("+10001-02-29T00:00:00Z", false),
        ("+2026-06-12T18:02:48.000Z", false),
        ("+02026-06-12T18:02:48.000Z", false),
        ("+09999-12-31T23:59:59.999Z", false),
        ("+5 account 1234", false),
        ("+58432-13-25T03:04:25.000Z", false),
        ("+58432-12-25T03:04:25.000Z trailing", false),
        ("+58432-12-25T03:04:25.000Z\u{301}", false),
        ("+\u{661}0000-01-01T00:00:00Z", false),
        ("+58432-12-25T03:04:25+05:30", true),
        ("+58432-12-25T24:00:00Z", false),
        ("+58432-12-25T03:04:25.Z", false),
        ("+999999999999999999999-01-01T00:00:00Z", true),
    ];
    for (stored_text, out_of_range) in timestamp_cases {
        let expected = if out_of_range { ("timestamp is outside 0001-9999", Some(stored_text)) } else { DOES_NOT_PARSE };
        assert_eq!(skipped_cell(Some(ColumnType::Timestamp), stored_text), expected, "{stored_text}");
    }
}
