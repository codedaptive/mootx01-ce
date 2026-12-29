/// How much of a row to include in a recall response. Per spec § 7.3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HydrationLevel {
    /// Emit the loaded row unchanged; ordering may read tied bodies separately.
    Structured,
    /// All rungs hydrated on demand.
    Full,
    /// Bitmap columns only — the lightest tier.
    BitmapOnly,
}
