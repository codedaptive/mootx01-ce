use super::BasisCodecError;

impl std::fmt::Display for BasisCodecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BasisCodecError::Truncated(m) => write!(f, "basis codec: truncated blob: {m}"),
            BasisCodecError::MagicMismatch(m) => write!(f, "basis codec: magic mismatch: {m}"),
            BasisCodecError::UnsupportedVersion(m) => {
                write!(f, "basis codec: unsupported version: {m}")
            }
            BasisCodecError::InvalidUtf8(m) => write!(f, "basis codec: invalid UTF-8: {m}"),
        }
    }
}

impl std::error::Error for BasisCodecError {}
