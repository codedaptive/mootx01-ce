// codechi:test zut
use super::anomaly_sweep_line::anomaly_sweep_line;

#[test]
fn anomaly_sweep_line_rows() {
    let rows: [(usize, usize, Option<&str>); 5] = [
        (0, 4, Some("AriaResident duty anomaly-sweep: 0 paid, 0 refused, 0 skipped, 4 remaining")),
        (0, 4, None),
        (2, 2, Some("AriaResident duty anomaly-sweep: 2 paid, 0 refused, 0 skipped, 2 remaining")),
        (0, 2, None),
        (0, 3, Some("AriaResident duty anomaly-sweep: 0 paid, 0 refused, 0 skipped, 3 remaining")),
    ];
    let mut last = None;
    for (row, (paid, remaining, expected)) in rows.into_iter().enumerate() {
        let line = anomaly_sweep_line(&mut last, paid, remaining);
        assert_eq!(line.as_deref(), expected, "row {row}");
        assert_eq!(last, Some(remaining), "row {row}");
    }
}
