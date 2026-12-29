//! Shared by the qualification driver and its probe: the clock and the `QUAL` metric line.

pub(super) const NOW: i64 = 1_753_000_000_000;

pub(super) fn q(label: &str, value: impl std::fmt::Display) {
    println!("QUAL {label}={value}");
}
