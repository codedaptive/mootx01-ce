// codechi:test zit
use crate::parity_decision::ParityDecision;
use crate::receipt_parity::ReceiptParity;

#[test]
fn parity_decision_follows_within_bar_and_the_bar() {
    let rows = [
        ("within_bar true, gap over the bar", Some(true), 0.02, 0.01, ParityDecision::OverBar),
        ("within_bar false, gap over the bar", Some(false), 0.06433, 0.01, ParityDecision::Reported),
        ("within_bar absent, gap over the bar", None, 0.02, 0.01, ParityDecision::OverBar),
        ("within_bar true, gap under the bar", Some(true), 0.005, 0.01, ParityDecision::Within),
        ("within_bar absent, gap under the bar", None, 0.005, 0.01, ParityDecision::Within),
        ("within_bar false, gap under the bar", Some(false), 0.005, 0.01, ParityDecision::Reported),
        ("within_bar false, gap not a number", Some(false), f64::NAN, 0.01, ParityDecision::Reported),
        ("within_bar absent, gap not a number", None, f64::NAN, 0.01, ParityDecision::OverBar),
        ("within_bar true, gap at the bar", Some(true), 0.01, 0.01, ParityDecision::Within),
    ];
    for (case, within_bar, gap, bar, expected) in rows {
        assert_eq!(ParityDecision::of(within_bar, gap, bar), expected, "{case}");
    }
}

#[test]
fn receipt_parity_reads_within_bar_and_own_reference_max_abs() {
    let rows = [
        (
            "within_bar true",
            r#"{"parity":{"within_bar":true,"own_reference":{"max_abs":0.006}}}"#,
            ReceiptParity { within_bar: Some(true), own_max_abs: Some(0.006) },
        ),
        (
            "within_bar false beside gate",
            r#"{"parity":{"gate":false,"within_bar":false,"own_reference":{"max_abs":0.06432811481226147}}}"#,
            ReceiptParity { within_bar: Some(false), own_max_abs: Some(0.06432811481226147) },
        ),
        (
            "within_bar absent",
            r#"{"parity":{"bar":0.01,"ok":false,"own_reference":{"max_abs":0.0107}}}"#,
            ReceiptParity { within_bar: None, own_max_abs: Some(0.0107) },
        ),
        (
            "parity absent",
            r#"{"reference_spans":200}"#,
            ReceiptParity { within_bar: None, own_max_abs: None },
        ),
    ];
    for (case, json, expected) in rows {
        assert_eq!(ReceiptParity::parse(json.as_bytes()).expect(case), expected, "{case}");
    }
}

#[test]
fn receipt_parity_follows_own_receipt_or_router_export() {
    let export = r#"{"members":{"fact_gliclass_fg_v35_s42":{"runtimes":{"coreai":{"coreai_vs_lab_max_abs_probability":0.0163},"candle":{"candle_vs_lab_max_abs_probability":0.005}}},"member_at_bar":{"runtimes":{"coreai":{"coreai_vs_lab_max_abs_probability":0.01}}}}}"#;
    let own = r#"{"parity":{"within_bar":true,"own_reference":{"max_abs":0.006}}}"#;
    let rows = [
        ("above the bar is false", None, "fact_gliclass_fg_v35_s42", "coreai", ReceiptParity { within_bar: Some(false), own_max_abs: Some(0.0163) }),
        ("at the bar is true", None, "member_at_bar", "coreai", ReceiptParity { within_bar: Some(true), own_max_abs: Some(0.01) }),
        ("below the bar is true", None, "fact_gliclass_fg_v35_s42", "candle", ReceiptParity { within_bar: Some(true), own_max_abs: Some(0.005) }),
        ("no entry is nil", None, "fact_gliclass_fg_v99_s1", "coreai", ReceiptParity { within_bar: None, own_max_abs: None }),
        ("an own receipt wins", Some(own), "fact_gliclass_fg_v35_s42", "coreai", ReceiptParity { within_bar: Some(true), own_max_abs: Some(0.006) }),
        (
            "the coreai folder key selects the entry, not gliclass-coreai",
            None,
            "fact_gliclass_fg_v35_s42",
            "gliclass-coreai",
            ReceiptParity { within_bar: None, own_max_abs: None },
        ),
    ];
    for (case, receipt, member, runtime, expected) in rows {
        let actual = ReceiptParity::from_receipt_or_export(receipt.map(str::as_bytes), Some(export.as_bytes()), member, runtime, 0.01);
        assert_eq!(actual.expect(case), expected, "{case}");
    }
}
