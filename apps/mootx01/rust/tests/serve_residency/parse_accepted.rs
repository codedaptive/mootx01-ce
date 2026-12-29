// codechi:test rit
//! `ServeResidency::parse`: accepted values.

use mootx01_cli::commands::serve::ServeResidency;
use persistence_kit::{ResidencyHint, ResidentIndexBudget};

use super::support::default_budget;

/// `raw` is accepted: no warning, and exactly this hint and budget.
fn assert_accepted(raw: &str, hint: ResidencyHint, budget: ResidentIndexBudget) {
    let parsed = ServeResidency::parse(raw);
    assert_eq!(parsed.hint, hint, "hint for {raw:?}");
    assert_eq!(parsed.budget, budget, "budget for {raw:?}");
    assert_eq!(parsed.warning, None, "an accepted value carries no warning: {raw:?}");
}

// ---------------------------------------------------------------------------
// parse: accepted values
// ---------------------------------------------------------------------------

#[test]
fn parse_empty_is_ram_with_the_default_fraction() {
    assert_accepted("", ResidencyHint::RamResident, default_budget());
}

#[test]
fn parse_ram_is_case_insensitive() {
    assert_accepted("RAM", ResidencyHint::RamResident, default_budget());
}

#[test]
fn parse_disk_is_case_insensitive_and_keeps_the_default_fraction() {
    assert_accepted("Disk", ResidencyHint::DiskBacked, default_budget());
}

#[test]
fn parse_ram_unbounded() {
    assert_accepted("ram:unbounded", ResidencyHint::RamResident, ResidentIndexBudget::Unbounded);
}

#[test]
fn parse_ram_50_percent() {
    assert_accepted("ram:50%", ResidencyHint::RamResident, ResidentIndexBudget::SystemFraction(0.5));
}

#[test]
fn parse_ram_100_percent() {
    assert_accepted("ram:100%", ResidencyHint::RamResident, ResidentIndexBudget::SystemFraction(1.0));
}

#[test]
fn parse_ram_512mb() {
    assert_accepted("ram:512mb", ResidencyHint::RamResident, ResidentIndexBudget::Bytes(536_870_912));
}

#[test]
fn parse_ram_2gb_is_case_insensitive() {
    assert_accepted("ram:2GB", ResidencyHint::RamResident, ResidentIndexBudget::Bytes(2_147_483_648));
}

/// The largest mebibyte count whose byte product is at most `i64::MAX`:
/// (2^43 - 1) * 2^20 = 2^63 - 2^20.
///
/// Note: the contract file printed 9223372035781033984 for this vector; that
/// number is the gibibyte edge below. 8796093022207 * 1048576 is
/// 9223372036853727232.
#[test]
fn parse_ram_largest_mebibyte_count_under_the_i64_bound() {
    assert_accepted(
        "ram:8796093022207mb",
        ResidencyHint::RamResident,
        ResidentIndexBudget::Bytes(9_223_372_036_853_727_232),
    );
}

/// The largest gibibyte count whose byte product is at most `i64::MAX`:
/// (2^33 - 1) * 2^30 = 2^63 - 2^30.
#[test]
fn parse_ram_largest_gibibyte_count_under_the_i64_bound() {
    assert_accepted(
        "ram:8589934591gb",
        ResidencyHint::RamResident,
        ResidentIndexBudget::Bytes(9_223_372_035_781_033_984),
    );
}
