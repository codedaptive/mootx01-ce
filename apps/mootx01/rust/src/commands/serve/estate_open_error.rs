use genius_locus_kit::EstatePostureMismatch;

use crate::commands::requested_posture::refusal_line;

pub enum EstateOpenError {
    PreEncryptionOrphan(String),
    Posture(String),
    PostureMismatch(EstatePostureMismatch),
}

impl EstateOpenError {
    pub(crate) fn served_line(&self) -> String {
        match self {
            Self::PreEncryptionOrphan(text) | Self::Posture(text) => {
                format!("mootx01 serve fatal: estate encryption posture unavailable: {text}")
            }
            Self::PostureMismatch(mismatch) => refusal_line("serve", mismatch),
        }
    }

    pub(crate) fn mount_reason(&self) -> String {
        match self {
            Self::PreEncryptionOrphan(text) => text.clone(),
            Self::Posture(text) => format!("estate encryption posture unavailable: {text}"),
            Self::PostureMismatch(mismatch) => format!("estate encryption posture unavailable: {mismatch}"),
        }
    }
}
