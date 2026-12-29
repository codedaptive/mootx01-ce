use genius_locus_kit::brain::duty_queue::DutyKind;

/// Formats one duty line. `refused` and `skipped` are
/// `DutyDrainReport::refused` and `DutyDrainReport::skipped_inadmissible`,
/// non-zero only for subject-backfill.
pub(crate) fn duty_log_line(kind: DutyKind, paid: usize, refused: usize, skipped: usize, remaining: usize) -> String {
    format!(
        "AriaResident duty {}: {paid} paid, {refused} refused, {skipped} skipped, {remaining} remaining",
        kind.wire_name()
    )
}
