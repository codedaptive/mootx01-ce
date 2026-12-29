//! Setup for the S-152 fixture-row check: the rows each historical fixture holds, by role.

/// One fixture row, by role: the packed hlc it stores and the three split columns it holds. A row written before
/// the split columns existed holds (0, 0, 0), the zero default that ADD COLUMN gives it.
pub(super) struct MappedRow {
    pub(super) role: u32,
    pub(super) hlc: substrate_types::hlc::HLC,
    pub(super) split: substrate_types::hlc::HLC,
}

pub(super) fn tuple(physical_time: i64, logical_count: i32, node_id: i32) -> substrate_types::hlc::HLC {
    substrate_types::hlc::HLC { physical_time, logical_count, node_id }
}

/// The rows each fixture holds, by role, from `historical_flat_fixtures.sql`. The packed hlc is `HLC::packed`, the
/// production encoder, so the expected values do not depend on a second copy of the bit layout. OLD_SHAPE has no
/// split columns and is checked separately.
pub(super) fn mapped_rows(variant: &str) -> Vec<MappedRow> {
    let zero = tuple(0, 0, 0);
    let row = |role, hlc, split| MappedRow { role, hlc, split };
    match variant {
        "HIST_SWIFT" => vec![
            row(1, zero, zero),
            row(2, tuple(1_000_000_000_000, 3, 7), zero),
            row(3, tuple(42, 1, 2), zero),
            row(4, tuple(0, 2, 1), tuple(0, 2, 1)),
            row(5, tuple(1_700_000_000_000_000, 7, 3), tuple(1_700_000_000_000_000, 7, 3)),
        ],
        "HIST_RUST" => vec![
            row(1, tuple(1_000_000_000, 0, 1), zero),
            row(2, tuple(1_000_000_001, 2, -1), zero),
            row(3, tuple(0, 4, 0), zero),
            row(4, tuple(1_790_000_000_000, 7, 1), tuple(1_790_000_000_000, 7, 1)),
            row(5, tuple(0, 65_535, 127), tuple(0, 65_535, 127)),
            row(6, zero, zero),
        ],
        "SENTINEL" => vec![row(1, tuple(1_000_000_000_000, 3, 7), zero)],
        "SENTINEL_ZERO" => vec![row(1, zero, zero)],
        "STALE_ROW" | "STALE_CHRONO" => vec![row(1, zero, zero), row(2, zero, zero)],
        "SENTINEL_RUST" => vec![row(1, tuple(1_000_000_000, 0, 1), zero)],
        "STALE_ROW_RUST" => vec![
            row(1, zero, zero),
            row(2, zero, zero),
            row(3, tuple(1_790_000_000_000, 7, 1), tuple(1_790_000_000_000, 7, 1)),
        ],
        other => panic!("no mapping for variant {other}"),
    }
}
