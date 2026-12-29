// codechi:test rit
use genius_locus_kit::GeniusLocusKitError;

#[test]
fn closed_estate_line_names_only_a_closed_estate() {
    let mut uuid = [0u8; 16];
    uuid[15] = 0x2A;
    let rows: [(&str, GeniusLocusKitError, Option<&str>); 2] = [
        (
            "estate not open",
            GeniusLocusKitError::EstateNotOpen { estate_uuid: uuid },
            Some("mootx01 drain: \u{2717} basis retrain failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit \u{2014} run `mootx01 drain` to retry"),
        ),
        ("counter exhausted", GeniusLocusKitError::CounterExhausted, None),
    ];
    for (row, error, expected) in rows {
        assert_eq!(super::closed_estate_line("drain", "basis retrain", &error).as_deref(), expected, "row: {row}");
    }
}
