/// Log severity of this diary entry. Scale-gapped encoding (0/2/4/6)
/// so future intermediate tiers can slot in without disturbing masks.
/// Per spec § 5.6, bits 4–6. Sentinels at raws 1, 3, 5, 7 fall back to
/// `Trace`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum DiarySeverity {
    Trace = 0,
    Info = 2,
    Warning = 4,
    Error = 6,
}
