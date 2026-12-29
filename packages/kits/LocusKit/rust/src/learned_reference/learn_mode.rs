/// Learn mode — cookbook §2.4 bit 12 (single bit).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LearnMode {
    ByReference,
    ByIngestion,
}
