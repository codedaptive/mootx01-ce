// codechi:test zut
use super::short_peak_line;

#[test]
fn short_peak_line_names_the_package_and_both_figures() {
    let rows = [
        ("lattice-classifier", 1, 162, "mootx01: lattice-classifier receipt peak 1 is below its installed file bytes, charged its installed file bytes: 162"),
        ("factoid_gliclass", 25, 3_584_593, "mootx01: factoid_gliclass receipt peak 25 is below its installed file bytes, charged its installed file bytes: 3584593"),
    ];
    for (package, measured, installed, expected) in rows {
        assert_eq!(short_peak_line(package, measured, installed), expected, "{package}");
    }
}
