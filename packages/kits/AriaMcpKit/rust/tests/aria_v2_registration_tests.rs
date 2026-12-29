// codechi:test rit
//! Registration-time refusals and digest inputs of the v2 surface: the call
//! chain's transform position space, the effective registry's identity
//! ownership, and the build identity's absence from the registry digest.
//! Twins of Swift `AriaV2CallChainTests`, `AriaV2RegistryFoundationTests` and
//! `AriaV2CapabilityDigestTests` by name.

use serving_lib::JsonValue;
use aria_mcp::v2::call_chain::{PreDecodeHook, V2CallChain, V2CallChainError, V2ChainRegistration};
use aria_mcp::v2::capability_digest::registry_capability_digest;
use aria_mcp::v2::operation::{
    V2Availability, V2AvailabilityInputs, V2HelpMetadata, V2OperationDescriptor, V2OperationEffect,
    V2ResultProjection, V2ToolAnnotations,
};
use aria_mcp::v2::registry::{V2CatalogInput, V2EffectiveRegistry, V2RegistryError};
use serde_json::json;

fn descriptor(identity: &str, public_name: &str) -> V2OperationDescriptor {
    V2OperationDescriptor {
        identity: identity.to_owned(),
        public_name: public_name.to_owned(),
        effect: V2OperationEffect::Read,
        availability: V2Availability::default(),
        input_schema: json!({"type": "object", "additionalProperties": false}),
        projection: V2ResultProjection { output_schema: json!({"type": "object"}), compact_text: true },
        help: V2HelpMetadata {
            description: "Search memories.".to_owned(),
            intents: vec!["search".to_owned()],
            example: None,
        },
        lens_lane_member: false,
        recipe_bindings: Vec::new(),
        annotations: V2ToolAnnotations::default(),
    }
}

/// Each phase has its own position space; two transform hooks at one position
/// are refused when the chain is built.
#[test]
fn duplicate_transform_positions_are_rejected_at_registration() {
    let identity: PreDecodeHook = std::sync::Arc::new(|_tool_name: &str, args: JsonValue| Ok(args));
    let result = V2CallChain::new(vec![
        V2ChainRegistration::new("concern-a").with_transform(10, identity.clone()),
        V2ChainRegistration::new("concern-b").with_transform(10, identity),
    ]);
    assert_eq!(result.err(), Some(V2CallChainError::DuplicateTransformPosition(10)));
}

/// Two descriptors that share an identity are refused, even under different
/// public names.
#[test]
fn effective_registry_rejects_duplicate_descriptor_ownership() {
    let result = V2EffectiveRegistry::build(
        V2CatalogInput {
            operations: vec![
                descriptor("memory.search", "moot_memory_search"),
                descriptor("memory.search", "moot_memory_get"),
            ],
            directory_records: Vec::new(),
        },
        V2AvailabilityInputs::new("test"),
    );
    assert_eq!(result.err(), Some(V2RegistryError::DuplicateIdentity("memory.search".to_owned())));
}

/// The registry digest hashes the callable definitions only: two registries
/// over the same operation that differ only in build id digest the same.
#[test]
fn build_id_exclusion() {
    let registry = |build_id: &str| {
        V2EffectiveRegistry::build(
            V2CatalogInput { operations: vec![descriptor("alpha", "moot_alpha")], directory_records: Vec::new() },
            V2AvailabilityInputs::new(build_id),
        )
        .expect("a single operation builds a registry")
    };
    assert_eq!(
        registry_capability_digest(&registry("build-one")),
        registry_capability_digest(&registry("build-two")),
    );
}
