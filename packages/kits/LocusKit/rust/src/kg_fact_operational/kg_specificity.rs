/// How specific the fact's claim is along the entity-to-instance
/// spectrum. Per spec § 5.6. Scale-gapped encoding (raws 0/2/4/6) so
/// future intermediate tiers can slot in without disturbing existing
/// equality or ordering masks. Sentinels at raws 1, 3, 5 are
/// intentionally absent and fall back to `General`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum KGSpecificity {
    General = 0,
    Domain = 2,
    Specific = 4,
    Instance = 6,
}
