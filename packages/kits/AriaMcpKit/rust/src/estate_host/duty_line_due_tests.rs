// codechi:test zut
use super::duty_line_due::duty_line_due;

#[test]
fn duty_line_due_sequence() {
    let reports: [(bool, usize); 9] = [
        (false, 188),
        (false, 188),
        (false, 188),
        (false, 187),
        (false, 187),
        (true, 187),
        (false, 187),
        (true, 0),
        (false, 0),
    ];
    let mut last = None;
    let mut printed = Vec::new();
    for (made_progress, remaining) in reports {
        printed.push(duty_line_due(last, made_progress, remaining));
        last = Some(remaining);
    }
    assert_eq!(printed, [true, false, false, true, false, true, false, true, false]);
}
