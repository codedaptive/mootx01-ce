/// Which bundle a row holds. `ActiveA` is the active centroid; the
/// active fold of currently-live members. `DepartedB` is the departed
/// accumulator, eager-folded at departure time. The string values map
/// to the SQLite `bundleKind` column verbatim (`"A"` / `"B"`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BundleKind {
    ActiveA,
    DepartedB,
}
