// derivation_preparation.rs: the outcome of preparing a received derivation.

use super::{DerivationDisposition, PreparedDerivationAcceptance};

#[derive(Clone, Debug)]
pub struct DerivationPreparation {
    pub disposition: DerivationDisposition,
    pub reason: Option<String>,
    pub prepared: Option<PreparedDerivationAcceptance>,
}
