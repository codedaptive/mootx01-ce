//! `CommunityDispatch::tool_specs`: the listing with no optional coordinator,
//! and with the LAN, transfer and Obsidian coordinators set.
//!
//! Integration group: its dispatch is set up over a temporary layout directory, where the coordinators keep their files.

use mootx01_cli::test_support::community::setup;
use mootx01_cli::community::lan::CommunityLanCoordinator;
use std::sync::Arc;

#[test]
fn a3_e12_all_six_estate_tools_are_listed() {
    let (_dir, _, d) = setup(false);
    let names: Vec<_> = d.tool_specs().into_iter().map(|spec| spec.name).collect();
    assert_eq!(names, ["moot_community_contract_identity", "moot_community_estate_inspect", "moot_community_estate_create", "moot_community_estate_open", "moot_community_estate_migrate", "moot_community_estate_recover", "moot_community_estate_cancel", "moot_community_review_dashboard", "moot_community_review_session", "moot_community_review_apply", "moot_community_review_reverse", "moot_community_review_resolve_duplicate", "moot_community_review_complete"]);
}

#[test]
fn lan_tools_appears_when_injected() {
    let (dir, _, d) = setup(false);
    let d = d.with_lan(Arc::new(CommunityLanCoordinator::new(dir.path().to_path_buf())));
    let names: Vec<_> = d.tool_specs().into_iter().map(|spec| spec.name).collect();
    assert_eq!(names.len(), 18);
    assert_eq!(&names[13..], ["moot_community_lan_status", "moot_community_lan_policy", "moot_community_lan_start", "moot_community_lan_stop", "moot_community_lan_refresh_eligibility"]);
}

#[test]
fn lan_tools_absent_when_nil() {
    let (_dir, _, d) = setup(false);
    let names: Vec<_> = d.tool_specs().into_iter().map(|spec| spec.name).collect();
    assert_eq!(names.len(), 13);
    assert!(names.iter().all(|name| !name.starts_with("moot_community_lan_")));
}

#[test]
fn six_obsidian_tools_in_list() {
    use mootx01_cli::community::obsidian::{CommunityObsidianCoordinator, VaultSync};
    use mootx01_cli::test_support::community::transfer::{fixed_clock, FakeTransferEstate, InlineRunner};
    use mootx01_cli::community::transfer::CommunityTransferCoordinator;
    use std::path::Path;
    use uuid::Uuid;

    struct FakeSync;
    impl VaultSync for FakeSync {
        fn start(&self, _: &Path) -> Result<(), String> { Ok(()) }
        fn stop(&self) {}
    }
    let (dir, _, d) = setup(false);
    let transfer = CommunityTransferCoordinator::new(Arc::new(FakeTransferEstate::default()), Arc::new(InlineRunner), dir.path().to_path_buf(), Arc::new(fixed_clock));
    let d = d.with_transfer(Arc::new(transfer));
    let without: Vec<_> = d.tool_specs().into_iter().map(|spec| spec.name).collect();
    assert_eq!(without.len(), 22);
    assert!(without.iter().all(|name| !name.starts_with("moot_community_obsidian_")));
    let obsidian = CommunityObsidianCoordinator::new(dir.path().to_path_buf(), Uuid::nil(), Arc::new(FakeSync), Arc::new(|| 0), None);
    let names: Vec<_> = d.with_obsidian(Arc::new(obsidian)).tool_specs().into_iter().map(|spec| spec.name).collect();
    assert_eq!(names.len(), 28);
    assert_eq!(names[12], "moot_community_review_complete");
    assert_eq!(&names[13..19], ["moot_community_obsidian_status", "moot_community_obsidian_authorization", "moot_community_obsidian_select_vault", "moot_community_obsidian_enable", "moot_community_obsidian_disable", "moot_community_obsidian_retry"]);
    assert_eq!(&names[19..], ["moot_community_transfer_import_source", "moot_community_transfer_import_plan", "moot_community_transfer_import_execute", "moot_community_transfer_export_destination", "moot_community_transfer_export_scopes", "moot_community_transfer_export_plan", "moot_community_transfer_export_execute", "moot_community_transfer_job_status", "moot_community_transfer_job_cancel"]);
}

#[test]
fn transfer_tools_in_list() {
    use mootx01_cli::test_support::community::transfer::{fixed_clock, FakeTransferEstate, InlineRunner};
    use mootx01_cli::community::transfer::CommunityTransferCoordinator;
    let (dir, _, d) = setup(false);
    let transfer = CommunityTransferCoordinator::new(Arc::new(FakeTransferEstate::default()), Arc::new(InlineRunner), dir.path().to_path_buf(), Arc::new(fixed_clock));
    let d = d.with_transfer(Arc::new(transfer)).with_lan(Arc::new(CommunityLanCoordinator::new(dir.path().to_path_buf())));
    let names: Vec<_> = d.tool_specs().into_iter().map(|spec| spec.name).collect();
    assert_eq!(names.len(), 27);
    assert_eq!(names[12], "moot_community_review_complete");
    assert_eq!(&names[13..22], ["moot_community_transfer_import_source", "moot_community_transfer_import_plan", "moot_community_transfer_import_execute", "moot_community_transfer_export_destination", "moot_community_transfer_export_scopes", "moot_community_transfer_export_plan", "moot_community_transfer_export_execute", "moot_community_transfer_job_status", "moot_community_transfer_job_cancel"]);
    assert_eq!(&names[22..], ["moot_community_lan_status", "moot_community_lan_policy", "moot_community_lan_start", "moot_community_lan_stop", "moot_community_lan_refresh_eligibility"]);
}
