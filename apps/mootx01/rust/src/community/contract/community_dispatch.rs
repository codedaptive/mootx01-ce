//! `CommunityDispatch`: the daemon's identity, its estate-lifecycle, review,
//! Obsidian, transfer and LAN coordinators, and the community tools' listing. `dispatch`
//! is its own `impl` file beside this one.

use std::sync::Arc;

use serde_json::{json, Map, Value};

use super::community_provider_state::CommunityProviderState;
use super::community_tool_spec::CommunityToolSpec;
use super::contract_constants::TOOL_PREFIX;
use super::empty_schema::empty_schema;
use crate::community::estate_lifecycle::EstateLifecycleCoordinator;
use crate::community::lan::{lan_tool_specs, CommunityLanCoordinator};
use crate::community::obsidian::{obsidian_tool_specs, CommunityObsidianCoordinator};
use crate::community::review::{review_tool_specs, CommunityReviewCoordinator};
use crate::community::transfer::{transfer_tool_specs, CommunityTransferCoordinator};

/// Dispatches the identity tool, the six estate-lifecycle tools, the six
/// review tools, the six Obsidian tools, the nine transfer tools and the five
/// LAN tools; the Obsidian, transfer and LAN tools are listed only when their
/// coordinator is set.
pub struct CommunityDispatch {
    pub(super) state: CommunityProviderState,
    pub(super) lifecycle: Option<Arc<EstateLifecycleCoordinator>>,
    pub(super) review: Option<Arc<CommunityReviewCoordinator>>,
    pub(super) obsidian: Option<Arc<CommunityObsidianCoordinator>>,
    pub(super) transfer: Option<Arc<CommunityTransferCoordinator>>,
    pub(super) lan: Option<Arc<CommunityLanCoordinator>>,
}

impl CommunityDispatch {
    pub fn new(state: CommunityProviderState, lifecycle: Option<Arc<EstateLifecycleCoordinator>>) -> Self {
        Self { state, lifecycle, review: None, obsidian: None, transfer: None, lan: None }
    }

    /// The same dispatch with `review` serving the review tools.
    pub fn with_review(self, review: Arc<CommunityReviewCoordinator>) -> Self {
        Self { review: Some(review), ..self }
    }

    /// The same dispatch with `obsidian` serving the Obsidian tools and
    /// listing them.
    pub fn with_obsidian(self, obsidian: Arc<CommunityObsidianCoordinator>) -> Self {
        Self { obsidian: Some(obsidian), ..self }
    }

    /// The same dispatch with `transfer` serving the transfer tools and
    /// listing them.
    pub fn with_transfer(self, transfer: Arc<CommunityTransferCoordinator>) -> Self {
        Self { transfer: Some(transfer), ..self }
    }

    /// The same dispatch with `lan` serving the LAN tools and listing them.
    pub fn with_lan(self, lan: Arc<CommunityLanCoordinator>) -> Self {
        Self { lan: Some(lan), ..self }
    }

    /// True for every name in the community tool namespace.
    pub fn is_community_tool(&self, name: &str) -> bool {
        name.starts_with(TOOL_PREFIX)
    }

    /// The identity tool, then the estate tools in Swift's order (inspect,
    /// create, open, migrate, recover, cancel), then the review tools in
    /// Swift's order (dashboard, session, apply, reverse, resolve_duplicate,
    /// complete), then, only with an Obsidian coordinator, the Obsidian tools
    /// in Swift's order (status, authorization, select_vault, enable, disable,
    /// retry), then, only with a transfer coordinator, the transfer tools
    /// in Swift's order (import source, plan, execute; export destination,
    /// scopes, plan, execute; job status, cancel), then, only with a LAN
    /// coordinator, the LAN tools in Swift's order (status, policy, start,
    /// stop, refresh_eligibility), as Swift lists each family only when its
    /// coordinator is set.
    pub fn tool_specs(&self) -> Vec<CommunityToolSpec> {
        let mut specs = vec![identity_spec()];
        specs.extend(estate_specs());
        specs.extend(review_tool_specs());
        if self.obsidian.is_some() {
            specs.extend(obsidian_tool_specs());
        }
        if self.transfer.is_some() {
            specs.extend(transfer_tool_specs());
        }
        if self.lan.is_some() {
            specs.extend(lan_tool_specs());
        }
        specs
    }
}

fn identity_spec() -> CommunityToolSpec {
    let fields = [
        "contractID",
        "contractVersion",
        "fixtureDigestAlgorithm",
        "fixtureDigest",
        "daemonInstanceID",
        "estateID",
    ];
    let properties: Map<String, Value> = fields.iter().map(|field| (field.to_string(), json!({"type": "string"}))).collect();
    CommunityToolSpec {
        name: "moot_community_contract_identity".into(),
        description: "Returns the identity of the running mootx01 community daemon: the contract coordinates, \
                      fixture-bundle digest, and the live instance and estate UUIDs."
            .into(),
        input_schema: empty_schema(),
        output_schema: json!({
            "type": "object",
            "properties": properties,
            "required": fields,
            "additionalProperties": false,
        }),
    }
}

fn estate_specs() -> Vec<CommunityToolSpec> {
    let one_string_field = |field: &str| {
        json!({
            "type": "object",
            "properties": {field: {"type": "string"}},
            "required": [field],
            "additionalProperties": false,
        })
    };
    let output_schema = json!({
        "type": "object",
        "properties": {"state": {"type": "string"}},
        "required": ["state"],
    });
    [
        ("inspect", "Returns the current estate lifecycle state. Read-only — never mutates the estate.", empty_schema()),
        ("create", "Creates a new estate. Permitted only when inspect returns needsCreation.", one_string_field("name")),
        ("open", "Opens an existing estate by its UUID.", one_string_field("estateID")),
        ("migrate", "Starts or reports a migration operation for the given plan.", one_string_field("planID")),
        ("recover", "Applies a recovery choice to an estate in a recoverable state.", one_string_field("choiceID")),
        ("cancel", "Cancels the current lifecycle operation.", one_string_field("operationID")),
    ]
    .into_iter()
    .map(|(verb, description, input_schema)| CommunityToolSpec {
        name: format!("moot_community_estate_{verb}"),
        description: description.into(),
        input_schema,
        output_schema: output_schema.clone(),
    })
    .collect()
}

#[cfg(test)] #[path = "community_dispatch_tests.rs"] mod tests;
