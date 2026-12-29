// codechi:test zit
use super::normalize_date::normalize_date;
use super::*;
#[test]
fn localized_date_times_preserve_supplied_precision_and_zone() {
    for date in ["June 20, 2027 at 10:00 UTC", "20 de junio de 2027 a las 10:00 UTC",
        "20 juin 2027 à 10:00 UTC", "20. Juni 2027 um 10:00 UTC", "20 giugno 2027 alle 10:00 UTC",
        "20 de junho de 2027 às 10:00 UTC", "2027年6月20日 10:00 UTC"] {
        let result=normalize_date(date).unwrap();assert_eq!(result.value,"2027-06-20T10:00Z");
        assert_eq!(result.precision,CanonicalTemporalPrecision::Minute);
    }
    for (raw,expected) in [("2027年6月20日10:00+09:00","2027-06-20T10:00+09:00"),
        ("20 juin 2027 à 10:00","2027-06-20T10:00"),("20 giugno alle 10:00 GMT","--06-20T10:00Z"),
        ("2027-06-20T10:00:45-05:00","2027-06-20T10:00:45-05:00")] {
        assert_eq!(normalize_date(raw).unwrap().value,expected);
    }
    assert_eq!(normalize_date("2027-06-20T10:00:45Z").unwrap().precision,CanonicalTemporalPrecision::Second);
    for invalid in ["20 junio 2027 a las 24:00 UTC","20 junio 2027 a las 10:60 UTC",
        "20 junio 2027 a las 10:00 CST","20 junio 2027 a las 10:00+14:01",
        "29 febrero 2027 a las 10:00 UTC","06/07/2027 10:00 UTC","junio 2027 10:00 UTC"] {
        assert!(normalize_date(invalid).is_none(),"invalid or ambiguous date-time: {invalid}");
    }
}
#[test]
fn named_dates_preserve_precision_and_calendar_validity_across_languages() {
    for date in ["March 12th", "12 de marzo", "12 mars", "12. März"] {
        assert_eq!(normalize_date(date).unwrap().value,"--03-12");
    }
    for date in ["29 de febrero de 2024", "29 février 2024", "29. Februar 2024"] {
        assert_eq!(normalize_date(date).unwrap().value,"2024-02-29");
    }
    assert_eq!(normalize_date("1er janvier 2025").unwrap().value,"2025-01-01");
    for date in ["29 de febrero de 2023", "31 avril 2024", "30. Februar 2024", "03/04/2024"] {
        assert!(normalize_date(date).is_none(),"invalid or ambiguous date: {date}");
    }
}
