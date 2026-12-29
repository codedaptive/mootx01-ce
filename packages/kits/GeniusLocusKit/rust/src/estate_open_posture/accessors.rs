// EstateOpenPosture accessors: the pending notice and plaintext.

use super::ENCRYPTION_PENDING_NOTICE;
use super::EstateOpenPosture;
use super::EstateOpenPostureKind;

impl EstateOpenPosture {
    /// The encryption-pending notice when this open reports one, else `None`.
    pub fn encryption_pending_notice(&self) -> Option<&'static str> {
        if self.encryption_pending { Some(ENCRYPTION_PENDING_NOTICE) } else { None }
    }

    /// Whether the estate opens without a key: the plaintext postures and `Off`.
    pub fn is_plaintext(&self) -> bool {
        matches!(self.kind, EstateOpenPostureKind::NewPlaintextDeclared | EstateOpenPostureKind::ExistingPlaintext | EstateOpenPostureKind::Off)
    }
}
