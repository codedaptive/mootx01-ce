use super::Confirmation;

impl Confirmation {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `Confirmation::Unconfirmed` for
    /// unrecognised raw values so retrieval-layer filters that exclude
    /// unconfirmed content fail closed rather than open.
    pub fn from_raw(v: i64) -> Confirmation {
        match v {
            0 => Confirmation::Unconfirmed,
            1 => Confirmation::UserConfirmed,
            2 => Confirmation::AutomatedConfirmed,
            3 => Confirmation::PeerConfirmed,
            4 => Confirmation::ActuatorConfirmed,
            _ => Confirmation::Unconfirmed,
        }
    }
}
