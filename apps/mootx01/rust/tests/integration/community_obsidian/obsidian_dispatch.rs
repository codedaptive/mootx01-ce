//! `obsidian_dispatch` routing the six Obsidian tools to a coordinator.
//!
//! Integration group: the coordinator it routes to reads and writes the
//! Obsidian sidecars in a temporary layout directory with a vault folder.

use mootx01_cli::test_support::community::obsidian::{obsidian_dispatch, Scratch};
use mootx01_cli::test_support::community::transfer::encode_base64;
use serde_json::json;

#[test]
fn all_endpoints_return_valid_shapes() {
    let scratch = Scratch::new();
    let coordinator = scratch.coordinator();
    let bookmark = encode_base64(scratch.url().as_bytes());
    for (name, args, expected) in [
        ("status", json!({}), json!({"state":"blocked","reason":"vault-authorization-missing"})),
        ("authorization", json!({}), json!({"state":"missing"})),
        ("select_vault", json!({"bookmark":bookmark,"displayName":"TestVault"}), json!({"outcome":"selected","vaultURL":scratch.url(),"displayName":"TestVault"})),
        ("enable", json!({}), json!({"outcome":"enabled"})),
        ("disable", json!({}), json!({"outcome":"disabledOnly"})),
        ("retry", json!({}), json!({"outcome":"refused","reason":"sync-not-retryable"})),
    ] {
        let result = obsidian_dispatch(Some(&coordinator), &format!("moot_community_obsidian_{name}"), &args).unwrap();
        assert_eq!(result["structuredContent"], expected, "{name}");
        let frames = result["content"].as_array().unwrap();
        assert_eq!(frames.len(), 1, "{name}");
        assert_eq!(frames[0]["type"], "text", "{name}");
        assert_eq!(serde_json::from_str::<serde_json::Value>(frames[0]["text"].as_str().unwrap()).unwrap(), expected, "{name}");
    }
}
