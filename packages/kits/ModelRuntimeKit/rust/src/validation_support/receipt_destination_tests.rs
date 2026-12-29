use std::ffi::OsStr;
use std::path::Path;
use super::receipt_destination;

#[test]
fn receipt_destination_uses_only_a_nonempty_override() {
    for (setting, expected) in [
        (None, "temp/load.json"),
        (Some(""), "temp/load.json"),
        (Some("chosen.json"), "chosen.json"),
        (Some("reports/run.json"), "reports/run.json"),
    ] {
        let path = receipt_destination(setting.map(OsStr::new), Path::new("temp"), "load.json");
        assert_eq!(path, Path::new(expected), "{setting:?}");
    }
}
