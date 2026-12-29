// CrossEncoderLaneState: the lane state an estate's cross encoder is in.

/// The lane state an estate's cross encoder is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossEncoderLaneState {
    /// The model's files checked out; the scorer is resident or loads at the next rerank.
    On,
    /// The model is missing or does not match its pinned hash.
    Off,
    /// The files are present but the last load failed; a retry is pending.
    TemporarilyUnavailable,
}

impl CrossEncoderLaneState {
    /// The wire value: `on`, `off` or `temporarily-unavailable`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Off => "off",
            Self::TemporarilyUnavailable => "temporarily-unavailable",
        }
    }
}
