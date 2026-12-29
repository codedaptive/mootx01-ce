// codechi:test rit

use crate::scratch;
use scratch::ScratchDir;

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit_migrations::MigrationChainReport;

/// The owner the upgrade passes to the maintenance open.
const OWNER: &str = "aria-mcp-default";

const OPEN_MILLIS: i64 = 1_790_300_000_000;

/// The estate file inside a scratch directory. The path is not created here.
fn estate_path(scratch: &ScratchDir) -> String {
    scratch.join("estate.sqlite").display().to_string()
}

#[test]
fn a_fresh_path_reports_no_unreadable_grants() {
    let scratch = ScratchDir::new("maintenance-open-fresh");
    let path = estate_path(&scratch);
    assert!(
        !scratch.join("estate.sqlite").exists(),
        "precondition: no estate file exists at the path"
    );

    let (registry, report) =
        EstateRegistry::new_sqlite_for_maintenance_with_report_at(&path, OWNER, OPEN_MILLIS)
            .expect("maintenance open with report creates a fresh estate");
    assert_eq!(
        report,
        MigrationChainReport::default(),
        "a fresh bare open is stamped current and runs no capsule"
    );
    drop(registry);
}
