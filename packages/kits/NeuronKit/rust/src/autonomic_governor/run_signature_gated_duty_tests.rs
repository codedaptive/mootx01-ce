use std::cell::{Cell, RefCell};

use genius_locus_kit::VerbDispatchError;

use super::run_signature_gated_duty::run_signature_gated_duty;

#[test]
fn signature_gated_duty_refused_read_stamps_nothing() {
    let refused = || {
        Some(Err(format!(
            "topology_change_signature: {:?}",
            VerbDispatchError::EstateQuiesced { estate_uuid: [7u8; 16] }
        )))
    };
    let answered = || Some(Ok("sig-1".to_owned()));
    let no_gate = || None;
    let cases: [(&str, Option<f64>, u64, &dyn Fn() -> Option<Result<String, String>>, bool, u32, Option<f64>, Option<&str>); 7] = [
        ("never fired, answered", None, 60_000, &answered, true, 1, Some(1_000.0), Some("sig-1")),
        ("not due", Some(990.0), 60_000, &answered, false, 0, Some(990.0), None),
        ("never fired, refused", None, 60_000, &refused, false, 1, None, None),
        ("due, refused", Some(900.0), 60_000, &refused, false, 1, Some(900.0), None),
        ("no gate read", None, 60_000, &no_gate, true, 1, Some(1_000.0), None),
        ("cadence 0, same instant", Some(1_000.0), 0, &answered, true, 1, Some(1_000.0), Some("sig-1")),
        ("cadence 0, earlier stamp", Some(999.5), 0, &answered, true, 1, Some(1_000.0), Some("sig-1")),
    ];

    for (label, last, cadence_ms, read, expected_fired, expected_reads, expected_last, expected_duty) in cases {
        let mut last_fired = last;
        let reads = Cell::new(0u32);
        let duty_got: RefCell<Option<String>> = RefCell::new(None);
        let fired = run_signature_gated_duty(
            "test gate",
            1_000.0,
            cadence_ms,
            &mut last_fired,
            || {
                reads.set(reads.get() + 1);
                read()
            },
            |s| *duty_got.borrow_mut() = Some(s),
        );
        assert_eq!(fired, expected_fired, "{label}: fired");
        assert_eq!(reads.get(), expected_reads, "{label}: reads");
        assert_eq!(last_fired, expected_last, "{label}: last fired");
        assert_eq!(duty_got.borrow().as_deref(), expected_duty, "{label}: duty");
    }

    for (label, initial) in [("refused then answered, never fired", None), ("refused then answered, due", Some(900.0))] {
        let mut last_fired = initial;
        let first = run_signature_gated_duty("test gate", 1_000.0, 60_000, &mut last_fired, refused, |_| {
            panic!("{label}: duty ran on a refused read")
        });
        assert!(!first, "{label}: first fired");
        assert_eq!(last_fired, initial, "{label}: first last fired");
        let duty_got: RefCell<Option<String>> = RefCell::new(None);
        let second = run_signature_gated_duty("test gate", 1_000.0, 60_000, &mut last_fired, answered, |s| {
            *duty_got.borrow_mut() = Some(s)
        });
        assert!(second, "{label}: second fired");
        assert_eq!(last_fired, Some(1_000.0), "{label}: second last fired");
        assert_eq!(duty_got.borrow().as_deref(), Some("sig-1"), "{label}: second duty");
    }
}
