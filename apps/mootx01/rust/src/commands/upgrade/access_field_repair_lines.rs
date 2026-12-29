pub(super) fn access_field_repair_lines(repaired: &locus_kit::access_field_repair::Counts) -> Vec<String> {
    let mut lines = vec![if repaired.total() == 0 {
        "  ✓ access fields: every sensitivity and trust value is declared, none secret and public".to_string()
    } else {
        format!("  ✓ access-field repair: {} drawer(s), {} fact(s) and {} tunnel(s) written to the next stricter declared, fileable access",
            repaired.drawers, repaired.kg_facts, repaired.tunnels)
    }];
    if repaired.forbidden_combinations > 0 {
        lines.push(format!("  · forbidden combinations: {} repaired row(s) now fail one (an accepted row above elevated, say) or carry an undeclared state; a row that fails one has its next gated edit refused until its state moves",
            repaired.forbidden_combinations));
    }
    lines
}
