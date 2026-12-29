use corpus_kit::encoder::EncoderError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanEncodeFailureKind {
    InferenceFailed,
    LoadFailed,
    EngineRefused,
    WrongVectorCount,
}

impl SpanEncodeFailureKind {
    pub fn of_error(error: &EncoderError) -> Option<Self> {
        match error {
            EncoderError::InferenceFailed(_) => Some(Self::InferenceFailed),
            EncoderError::LoadFailed(_) | EncoderError::ModelUnavailable(_) | EncoderError::TokenizerMismatch { .. } => {
                Some(Self::LoadFailed)
            }
            EncoderError::EngineRefused(_) => Some(Self::EngineRefused),
            EncoderError::DeadlineExceeded(_) | EncoderError::ModelDead(_) => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::InferenceFailed => "inference failed",
            Self::LoadFailed => "load failed",
            Self::EngineRefused => "engine refused",
            Self::WrongVectorCount => "wrong vector count",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_names_each_kind() {
        let rows = [
            (SpanEncodeFailureKind::InferenceFailed, "inference failed"),
            (SpanEncodeFailureKind::LoadFailed, "load failed"),
            (SpanEncodeFailureKind::EngineRefused, "engine refused"),
            (SpanEncodeFailureKind::WrongVectorCount, "wrong vector count"),
        ];
        for (kind, label) in rows {
            assert_eq!(kind.label(), label, "{kind:?}");
        }
    }

    #[test]
    fn of_error_classifies_every_encoder_error() {
        let rows = [
            (EncoderError::InferenceFailed("x".into()), Some(SpanEncodeFailureKind::InferenceFailed)),
            (EncoderError::LoadFailed("x".into()), Some(SpanEncodeFailureKind::LoadFailed)),
            (EncoderError::ModelUnavailable("x".into()), Some(SpanEncodeFailureKind::LoadFailed)),
            (
                EncoderError::TokenizerMismatch { expected: "a".into(), actual: "b".into() },
                Some(SpanEncodeFailureKind::LoadFailed),
            ),
            (EncoderError::EngineRefused("x".into()), Some(SpanEncodeFailureKind::EngineRefused)),
            (EncoderError::DeadlineExceeded("x".into()), None),
            (EncoderError::ModelDead("x".into()), None),
        ];
        for (error, kind) in rows {
            assert_eq!(SpanEncodeFailureKind::of_error(&error), kind, "{error:?}");
        }
    }
}
