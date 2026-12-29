/// Strength axis — scale-gapped encoding (raws 0/2/4/6) so future
/// intermediate tiers can slot in without disturbing existing equality
/// or ordering masks. Per spec § 5.6. Sentinels: raws 1, 3, 5, 7
/// resolve to `Weak` (the zero-case fallback) so a future intermediate
/// tier can be added without renumbering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum TunnelStrength {
    Weak = 0,
    Normal = 2,
    Strong = 4,
    LoadBearing = 6,
}
