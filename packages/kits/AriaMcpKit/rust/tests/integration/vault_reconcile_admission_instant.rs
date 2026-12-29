use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use aria_mcp::v2::data_mobility::{V2DataMobilityService, V2VaultReconcileRequest};
use aria_mcp::v2::data_mobility_lower::DirectDataMobilityLower;

use crate::scratch::ScratchDir;
use crate::vault_reconcile_support::Authority;

#[test]
fn vault_reconcile_apply_stamps_the_admission_instant() {
    let registry = EstateRegistry::new_inmemory_bare();
    let authority = Authority { estate_id: registry.default.estate_id, estate_handle: registry.default.handle };
    let service = V2DataMobilityService::new(authority, DirectDataMobilityLower::new(&registry));
    let scratch = ScratchDir::new("aria-v2-reconcile-instant");
    std::fs::create_dir_all(scratch.path()).expect("scratch root");
    vault_kit::VaultExportManifest::merge(&BTreeMap::new(), 0, scratch.path()).expect("empty manifest");
    std::fs::write(scratch.join("Fresh.md"), "# Fresh\n\ninstant-pinned reconcile note\n").expect("write note");
    service.vault_reconcile(V2VaultReconcileRequest {
        vault_path: scratch.path().display().to_string(), apply: Some(true), estate_id: None,
    }).expect("apply reconcile");
    let drawers = registry.default.coord.lock().unwrap().all_drawers(&registry.default.handle).expect("drawers");
    let imported = drawers.iter().find(|d| d.content.contains("instant-pinned reconcile note")).expect("imported drawer");
    assert_eq!(imported.filed_at, 1_700_000_456_000);
    let manifest = vault_kit::VaultExportManifest::read(scratch.path()).expect("read manifest").expect("manifest");
    assert_eq!(manifest.exported_at, "2023-11-14T22:20:56Z");
}
