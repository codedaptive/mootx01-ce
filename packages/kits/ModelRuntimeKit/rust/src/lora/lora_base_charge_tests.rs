// codechi:test zut
use crate::{InstalledModelPackage, PinnedFile};
use super::lora_base_charge;

fn installed(sizes: &[i64]) -> InstalledModelPackage {
    let files = sizes.iter().enumerate().map(|(index, bytes)| PinnedFile {
        path: format!("file-{index}"), sha256: "c".repeat(64), bytes: *bytes,
    }).collect();
    InstalledModelPackage::new("base", "lora-base", "onnx", &"a".repeat(64), &format!("base@{}", "b".repeat(64)), files)
        .unwrap()
}

#[test]
fn base_charge_is_the_larger_of_measured_peak_and_installed_bytes() {
    let package = installed(&[300, 200]);
    let oversized = installed(&[i64::MAX, 1]);
    let rows = [
        ("peak larger", Some(900), Some(&package), 900),
        ("installed larger", Some(400), Some(&package), 500),
        ("no peak", None, Some(&package), 500),
        ("no record", Some(400), None, 400),
        ("neither", None, None, 0),
        ("saturates", Some(1), Some(&oversized), i64::MAX),
    ];
    for (case, peak, record, expected) in rows {
        assert_eq!(lora_base_charge(peak, record), expected, "{case}");
    }
}
