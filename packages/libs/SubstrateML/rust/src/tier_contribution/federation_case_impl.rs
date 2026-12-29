// tier_contribution/federation_case_impl.rs
//
// Inherent impl of `FederationCase`.

use super::FederationCase;

impl FederationCase {
    pub fn raw(&self) -> u32 { *self as u32 }
    pub fn from_raw(v: u32) -> Option<Self> {
        match v {
            1 => Some(FederationCase::Household),
            2 => Some(FederationCase::Fleet),
            3 => Some(FederationCase::Industry),
            _ => None,
        }
    }
}
