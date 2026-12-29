//! `LanAuthentication`: the state of the active LAN credential.

/// Whether the bearer token minted at `lan_start` can be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanAuthentication {
    /// A token exists and has not expired.
    Valid,
    /// A token was minted but its validity window has passed.
    Expired,
    /// No token has been minted for this serving session.
    NotObtained,
}

impl LanAuthentication {
    /// The contract's wire value.
    pub fn wire(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Expired => "expired",
            Self::NotObtained => "notObtained",
        }
    }
}

#[cfg(test)]
#[path = "lan_authentication_tests.rs"]
mod tests;
