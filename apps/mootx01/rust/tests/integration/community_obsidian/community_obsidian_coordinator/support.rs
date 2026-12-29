//! The stamp and the `Scratch` steps every piece uses.

use mootx01_cli::community::obsidian::CommunityObsidianCoordinator;
use mootx01_cli::test_support::community::obsidian::Scratch;
use serde_json::{json, Value};

pub(super) const STAMP: &str = "2025-11-16T13:33:20.000Z";

/// The steps these tests add to `Scratch`: select its vault through a
/// coordinator, and write the two sidecars directly.
pub(super) trait CoordinatorSteps {
    fn select(&self, coordinator: &CommunityObsidianCoordinator);
    fn state(&self, value: Value);
    fn auth(&self, estate: &str, url: &str, renewal: bool, reason: Option<&str>);
}

impl CoordinatorSteps for Scratch {
    fn select(&self, coordinator: &CommunityObsidianCoordinator) {
        assert_eq!(coordinator.select_vault(self.url().as_bytes(), "Notes")["structuredContent"],
                   json!({"outcome":"selected", "vaultURL":self.url(), "displayName":"Notes"}));
    }

    fn state(&self, value: Value) { self.write("obsidian-state.json", value); }

    fn auth(&self, estate: &str, url: &str, renewal: bool, reason: Option<&str>) {
        let mut auth = json!({"estateID":estate, "vaultURL":url, "displayName":"Notes",
                              "bookmarkData":"ZmlsZTovLy92YXVsdA==", "needsRenewal":renewal});
        if let Some(reason) = reason { auth["renewalReason"] = json!(reason); }
        self.write("obsidian-authorization.json", auth);
    }
}
