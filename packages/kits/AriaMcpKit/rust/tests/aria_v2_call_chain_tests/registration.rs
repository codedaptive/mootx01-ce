// codechi:test zit
//! Registration rejects duplicate concern names and duplicate positions.

use aria_mcp::v2::call_chain::{
    V2CallChain, V2CallChainError, V2ChainRegistration, V2EgressHook,
};

// ---------------------------------------------------------------------------
// 12
// ---------------------------------------------------------------------------

#[test]
fn duplicate_concern_names_are_rejected_at_registration() {
    let result = V2CallChain::new(vec![
        V2ChainRegistration::new("shared-name"),
        V2ChainRegistration::new("shared-name"),
    ]);
    assert_eq!(
        result.unwrap_err(),
        V2CallChainError::DuplicateConcernName("shared-name".to_owned())
    );
}

// ---------------------------------------------------------------------------
// 13
// ---------------------------------------------------------------------------

#[test]
fn duplicate_ingress_positions_are_rejected_at_registration() {
    let result = V2CallChain::new(vec![
        V2ChainRegistration::new("concern-a")
            .with_ingress(10, Box::new(|_, args| Ok((args, None)))),
        V2ChainRegistration::new("concern-b")
            .with_ingress(10, Box::new(|_, args| Ok((args, None)))),
    ]);
    assert_eq!(
        result.unwrap_err(),
        V2CallChainError::DuplicateIngressPosition(10)
    );
}

// ---------------------------------------------------------------------------
// 14
// ---------------------------------------------------------------------------

#[test]
fn duplicate_egress_positions_are_rejected_at_registration() {
    let result = V2CallChain::new(vec![
        V2ChainRegistration::new("concern-a")
            .with_egress(10, V2EgressHook::Transform(Box::new(|_, r, _| Ok(r)))),
        V2ChainRegistration::new("concern-b")
            .with_egress(10, V2EgressHook::Transform(Box::new(|_, r, _| Ok(r)))),
    ]);
    assert_eq!(
        result.unwrap_err(),
        V2CallChainError::DuplicateEgressPosition(10)
    );
}
