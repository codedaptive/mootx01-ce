// codechi:test rit
use super::*;

#[test]
fn access_field_repair_lines_report_written_rows_and_forbidden_combinations() {
    use locus_kit::access_field_repair::Counts;
    assert_eq!(access_field_repair_lines(&Counts {
            drawers: 2, kg_facts: 3, tunnels: 1, forbidden_combinations: 1 }), vec![
        "  ✓ access-field repair: 2 drawer(s), 3 fact(s) and 1 tunnel(s) written to the next stricter declared, fileable access".to_string(),
        "  · forbidden combinations: 1 repaired row(s) now fail one (an accepted row above elevated, say) or carry an undeclared state; a row that fails one has its next gated edit refused until its state moves".to_string(),
    ], "rows written, one into a forbidden combination");
    assert_eq!(access_field_repair_lines(&Counts::default()), vec![
        "  ✓ access fields: every sensitivity and trust value is declared, none secret and public".to_string(),
    ], "nothing written");
}
