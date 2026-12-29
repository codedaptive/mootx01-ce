//! Admission of a compatibility tuple. Twin of Swift
//! `FirstPartyProviderCatalog.admittedContractVersion`.

use serde_json::{Map, Value};

use super::super::{
    catalog, CONTRACT_VERSION, LEGACY_CAPABILITY_DIGEST, LEGACY_CONTRACT_VERSION, PREVIOUS_CAPABILITY_DIGEST,
    PREVIOUS_CONTRACT_VERSION, PRIOR_CAPABILITY_DIGEST, PRIOR_CONTRACT_VERSION, SUPPORTED_ARIA_VERSION,
};

/// The contract version `compatibility` pins: the current tuple or the exact
/// 1.2.0, 1.1.0 or 1.0.0 tuple, with exactly the three tuple keys. Each
/// version is paired with its own grammar in [`super::validate_arguments`], so a
/// version claim never unlocks a newer field.
pub fn admitted_contract_version(compatibility: &Map<String, Value>) -> Option<&'static str> {
    let exact_keys = compatibility.len() == 3
        && ["contract_version", "aria_supported_version", "capability_digest"]
            .iter()
            .all(|key| compatibility.contains_key(*key));
    if !exact_keys || compatibility["aria_supported_version"].as_str() != Some(*SUPPORTED_ARIA_VERSION) {
        return None;
    }
    let version = compatibility["contract_version"].as_str()?;
    let digest = compatibility["capability_digest"].as_str()?;
    [
        (*CONTRACT_VERSION, catalog::digest()),
        (*PREVIOUS_CONTRACT_VERSION, *PREVIOUS_CAPABILITY_DIGEST),
        (*PRIOR_CONTRACT_VERSION, *PRIOR_CAPABILITY_DIGEST),
        (*LEGACY_CONTRACT_VERSION, *LEGACY_CAPABILITY_DIGEST),
    ]
    .into_iter()
    .find(|(admitted, admitted_digest)| *admitted == version && *admitted_digest == digest)
    .map(|(admitted, _)| admitted)
}
