#[test]
fn write_telemetry_off_asks_to_write_the_telemetry_off_variable() {
    let mut writes = Vec::new();
    super::write_telemetry_off(|key, value| writes.push((key.to_string(), value.to_string())));
    assert_eq!(writes, vec![("ORT_DISABLE_TELEMETRY".to_string(), "1".to_string())]);
}
