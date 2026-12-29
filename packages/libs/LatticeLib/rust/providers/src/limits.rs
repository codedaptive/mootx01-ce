pub(crate) const SEQUENCE_LENGTH: usize = 1024;
pub(crate) const LABEL_TOKEN_ID: u32 = 50_368;
pub(crate) const TEXT_TOKEN_ID: u32 = 50_369;
pub(crate) const PAD_TOKEN_ID: u32 = 50_283;
/// Windows are refused beyond this many, never silently truncated (Swift twin
/// `LatticePrompt.maximumWindows`).
pub(crate) const MAX_WINDOWS: usize = 32;
/// UTF-8 bytes of source text accepted per request (Swift twin
/// `LatticeClassifierBackend.maximumTextBytes`).
pub(crate) const MAX_TEXT_BYTES: usize = 131_072;
pub(crate) const FGZ_LABELS: usize = 14;
