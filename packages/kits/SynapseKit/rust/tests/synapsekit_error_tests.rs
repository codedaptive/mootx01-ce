// codechi:test zit
//! Tests for the SynapseKit error predicates.

use synapsekit::SynapseKitError;

#[test]
fn shadow_mutation_busy_predicate() {
    let busy = "vector store is inside a shadow mutation transaction";
    let cases = vec![
        ("busy store", SynapseKitError::StoreUnavailable(busy.into()), true),
        ("other store error", SynapseKitError::StoreUnavailable("disk full".into()), false),
        ("trailing space", SynapseKitError::StoreUnavailable(format!("{busy} ")), false),
        ("invalid payload", SynapseKitError::InvalidPayload(busy.into()), false),
        ("embedding failure", SynapseKitError::EmbeddingFailed("x".into()), false),
    ];

    for (label, error, expected) in cases {
        assert_eq!(error.is_shadow_mutation_busy(), expected, "{label}");
    }
}
