use std::{collections::HashSet, fs, path::Path};

use aria_mcp::estate_registry::EstateRegistry;
use sha2::{Digest, Sha256};
use vault_kit::{VaultExportManifest, VaultExportManifestEntry};
use crate::test_support::SelectedV2Session;

use super::support::{data, drawer_contents, only, paths, reconcile, vault, write_note};

fn certified_manifest(vault: &Path, paths: &[&str]) -> VaultExportManifest {
    let stamps = paths.iter().map(|path| {
        let hash = format!("{:x}", Sha256::digest(fs::read(vault.join(path)).unwrap()));
        ((*path).to_owned(), VaultExportManifestEntry::new(hash, None))
    }).collect();
    VaultExportManifest::merge(&stamps, 0, vault).unwrap()
}

#[test]
fn reconcile_cross_estate_imports_only_the_surfaced_missing_set_and_converges() {
    let (_scratch, vault) = vault();
    write_note(&vault, "Shared.md", "cross estate import payload");
    let source_manifest = certified_manifest(&vault, &["Shared.md"]);

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let dry = reconcile(&session, &vault, false);
    assert_eq!(paths(&dry, "added"), HashSet::new());
    assert_eq!(paths(&dry, "modified"), HashSet::new());
    assert_eq!(paths(&dry, "deleted"), HashSet::new());
    assert_eq!(paths(&dry, "missing"), only("Shared.md"));
    assert_eq!(data(&dry)["candidate_count"], serde_json::json!(0));
    assert_eq!(data(&dry)["import_set_count"], serde_json::json!(1));
    assert_eq!(data(&dry)["missing_count"], serde_json::json!(1));
    assert_eq!(data(&dry)["candidates"], serde_json::json!([]));

    let applied = reconcile(&session, &vault, true);
    assert!(data(&applied).get("applied").is_none());
    assert_eq!(applied["content"][0]["text"], "Vault reconciliation complete.");
    assert_eq!(paths(&applied, "added"), HashSet::new());
    assert_eq!(paths(&applied, "modified"), HashSet::new());
    assert_eq!(paths(&applied, "deleted"), HashSet::new());
    assert_eq!(paths(&applied, "missing"), only("Shared.md"));
    assert_eq!(data(&applied)["candidate_count"], serde_json::json!(0));
    assert_eq!(data(&applied)["import_set_count"], serde_json::json!(1));
    assert_eq!(data(&applied)["missing_count"], serde_json::json!(1));
    assert!(drawer_contents(&session).iter().any(|content| content.contains("cross estate import payload")));
    let restamped = VaultExportManifest::read(&vault).unwrap().unwrap();
    assert_eq!(restamped.files["Shared.md"].sha256, source_manifest.files["Shared.md"].sha256,
        "apply must re-stamp the imported path with the current vault hash");

    let converged = reconcile(&session, &vault, false);
    assert_eq!(paths(&converged, "added"), HashSet::new());
    assert_eq!(paths(&converged, "modified"), HashSet::new());
    assert_eq!(paths(&converged, "deleted"), HashSet::new());
    assert_eq!(paths(&converged, "missing"), HashSet::new());
    assert_eq!(data(&converged)["candidate_count"], serde_json::json!(0));
    assert_eq!(data(&converged)["missing_count"], serde_json::json!(0));
    assert_eq!(data(&converged)["import_set_count"], serde_json::json!(0));
}
