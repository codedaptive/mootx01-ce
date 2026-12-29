// codechi:test zit
use context_distill_lib::selection::intent_span_selection_with_budget as select;

#[test]
fn structural_gate_admits_large_low_complexity_source() {
    let source = format!("# Notes\n\n```text\n{}\n```\n", "entry ".repeat(6000));
    assert!(source.len() > 32768);
    let gated = select(&source, 0, true, true);
    assert!(gated.selection_details.get("compression_skipped").is_none());
    assert_eq!(gated.compact_core, select(&source, 0, true, false).compact_core);
}

#[test]
fn structural_gate_admits_threshold_inclusive() {
    // Atomizes and runs budgeted selection at the exact 1,500-atom admission boundary; fewer atoms cannot test it.
    let source = vec!["- Repeated fact."; 1500].join("\n");
    assert_eq!(context_distill_lib::atoms::intent_atoms_with_peer_dialogue(&source, true).atoms.len(), 1500);
    assert!(select(&source, 0, true, true).selection_details.get("compression_skipped").is_none());
}

#[test]
fn structural_gate_rejects_only_above_threshold_and_preserves_whitespace() {
    let source = format!("\n  {}\n  ", (0..1501).map(|i| format!("- Fact {i}.")).collect::<Vec<_>>().join("\n"));
    let result = select(&source, 0, true, true);
    assert_eq!(result.compact_core, source);
    assert_eq!(result.selection_details["compression_skipped"], true);
    assert_eq!(result.selection_details["unsafe_to_distill"], true);
    assert_eq!(result.selection_details["atom_count"], 1501);
    assert_eq!(result.selection_details["atom_limit"], 1500);
}

#[test]
fn structural_gate_does_not_change_old_work_budget_case() {
    let source = (0..250).map(|i| format!("Unique item {i} describes orchard storage.")).collect::<Vec<_>>().join("\n");
    let gated = select(&source, 0, true, true);
    assert!(gated.selection_details.get("compression_skipped").is_none());
    assert_eq!(gated.compact_core, select(&source, 0, true, false).compact_core);
}
