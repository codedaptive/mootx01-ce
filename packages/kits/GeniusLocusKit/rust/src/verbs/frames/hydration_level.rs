// hydration_level.rs: the hydration level of a recall.

/// Hydration level for recall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HydrationLevel {
    Structured,
    Full,
    BitmapOnly,
}
