// codechi:test rit
use genius_locus_kit::{VerbDispatchError, VerbError};

#[test]
fn basis_retrain_owed_error_line_prints_closed_estate_or_warning() {
    let mut closed_uuid = [0u8; 16];
    closed_uuid[15] = 0x2A;
    let rows: [(&str, VerbDispatchError, &str); 2] = [
        (
            "closed",
            VerbDispatchError::EstateNotOpen { estate_uuid: closed_uuid },
            "mootx01 drain: \u{2717} basis retrain failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit \u{2014} run `mootx01 drain` to retry",
        ),
        (
            "underlying",
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure {
                verb: "basis_retrain_owed".to_string(),
                reason: "disk".to_string(),
            }),
            "mootx01 drain warning: basis retrain error: verb 'basis_retrain_owed' failed in underlying estate: disk \u{2014} continuing",
        ),
    ];
    for (row, error, expected) in rows {
        assert_eq!(super::basis_retrain_owed_error_line(&error), expected, "row: {row}");
    }
}
