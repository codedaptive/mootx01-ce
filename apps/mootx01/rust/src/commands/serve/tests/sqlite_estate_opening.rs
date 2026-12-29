use aria_mcp::estate_registry::EstateOpening;
use persistence_kit::ResidencyHint;

use super::super::sqlite_estate_opening::sqlite_estate_opening;

#[test]
fn sqlite_estate_opening_keeps_base_and_sets_requested_residency() {
    let cases = [
        (
            "registered disk",
            EstateOpening::REGISTERED,
            ResidencyHint::DiskBacked,
            EstateOpening { residency_hint: ResidencyHint::DiskBacked, ..EstateOpening::REGISTERED },
        ),
        (
            "registered ram",
            EstateOpening::REGISTERED,
            ResidencyHint::RamResident,
            EstateOpening { residency_hint: ResidencyHint::RamResident, ..EstateOpening::REGISTERED },
        ),
        (
            "transient disk",
            EstateOpening::TRANSIENT,
            ResidencyHint::DiskBacked,
            EstateOpening { residency_hint: ResidencyHint::DiskBacked, ..EstateOpening::TRANSIENT },
        ),
        (
            "transient ram",
            EstateOpening::TRANSIENT,
            ResidencyHint::RamResident,
            EstateOpening { residency_hint: ResidencyHint::RamResident, ..EstateOpening::TRANSIENT },
        ),
    ];
    for (name, base, hint, expected) in cases {
        assert_eq!(sqlite_estate_opening(base, hint), expected, "{name}");
    }
}
