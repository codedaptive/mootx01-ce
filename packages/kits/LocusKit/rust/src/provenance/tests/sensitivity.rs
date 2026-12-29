// codechi:test zit
use crate::provenance::Sensitivity;

// --- Sensitivity raw values (cookbook §2.5 bits 30-35, scale-gapped) ---

#[test]
fn sensitivity_raw_values_scale_gapped() {
    assert_eq!(Sensitivity::Normal.raw_value(), 0);
    assert_eq!(Sensitivity::Elevated.raw_value(), 16);
    assert_eq!(Sensitivity::Restricted.raw_value(), 32);
    assert_eq!(Sensitivity::Secret.raw_value(), 48);
}

#[test]
fn sensitivity_scale_gap_values_fall_back() {
    assert_eq!(Sensitivity::from_raw(1), Sensitivity::Normal);
    assert_eq!(Sensitivity::from_raw(63), Sensitivity::Normal);
}

#[test]
fn sensitivity_from_raw_fail_closed_table() {
    let mismatches: Vec<_> = (0..=63).chain([-1, i64::MIN, 64]).filter_map(|raw| {
        let expected = match raw {
            0 => Sensitivity::Normal,
            16 => Sensitivity::Elevated,
            32 => Sensitivity::Restricted,
            48 => Sensitivity::Secret,
            _ => Sensitivity::Secret,
        };
        let actual = Sensitivity::from_raw_fail_closed(raw);
        (actual != expected).then(|| format!("raw {raw}: expected {expected:?}, got {actual:?}"))
    }).collect();
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
