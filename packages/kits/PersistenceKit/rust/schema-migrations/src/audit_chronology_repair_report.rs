#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditChronologyRepairReport {
    pub rows_repaired: i64,
    pub rebuilt_indexes: Vec<String>,
}
