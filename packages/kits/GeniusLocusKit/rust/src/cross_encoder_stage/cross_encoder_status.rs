// CrossEncoderStatus: what the stage did for one recall.

/// What the stage did for one recall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrossEncoderStatus {
    /// The scorer ran and the head's logits fill the cross column.
    Applied,
    /// The directive said bypass (or there was nothing to do).
    Bypassed,
    /// `apply` was requested and could not run; `reason` says why and the
    /// incoming order stands. `recall.cross_encoder_degraded` is also on
    /// `degraded_stages`.
    Degraded,
}

impl CrossEncoderStatus {
    /// The wire string: `applied`, `bypassed` or `degraded`.
    pub fn raw_value(self) -> &'static str {
        match self {
            CrossEncoderStatus::Applied => "applied",
            CrossEncoderStatus::Bypassed => "bypassed",
            CrossEncoderStatus::Degraded => "degraded",
        }
    }
}
