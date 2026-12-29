// codechi:test rit
// `EstateAdmin`'s provision lifetime: Durable by default, Ephemeral when a test names it.

use std::path::PathBuf;

use genius_locus_kit::EstateLifetime;

use super::support::TEST_NOW_SECS;
use crate::admin_payloads::EstateAdminRequest;
use crate::estate_admin::EstateAdmin;

#[test]
fn provision_lifetime_is_durable_by_default_and_ephemeral_when_given() {
    struct ScratchDir(PathBuf);

    impl Drop for ScratchDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    let scratch = ScratchDir(std::env::temp_dir().join(format!(
        "moot-mgr-lifetime-{}",
        uuid::Uuid::new_v4()
    )));
    let ephemeral_identity = scratch.0.join("ephemeral/identity");
    let durable = EstateAdmin::new(
        scratch.0.join("durable/estates").to_string_lossy().into_owned(),
        scratch.0.join("durable/identity"),
    );
    assert_eq!(
        durable.lifetime,
        EstateLifetime::Durable,
        "the default lifetime must be Durable"
    );
    let mut ephemeral = EstateAdmin::new(
        scratch.0.join("ephemeral/estates").to_string_lossy().into_owned(),
        &ephemeral_identity,
    )
    .with_lifetime(EstateLifetime::Ephemeral);
    assert_eq!(
        ephemeral.lifetime,
        EstateLifetime::Ephemeral,
        "the explicit lifetime must be Ephemeral"
    );
    let request = EstateAdminRequest {
        estate_name: "LifetimeScratch".to_string(),
        kind: "LocusOnly".to_string(),
        // SQLite verifies Ephemeral provisioning leaves no persistent identity.
        backend: "SQLite".to_string(),
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: "None".to_string(),
        owner: "lifetime-tests".to_string(),
    };

    assert!(ephemeral.provision(&request, TEST_NOW_SECS).expect("ephemeral provision").ok);
    match std::fs::read_dir(&ephemeral_identity) {
        Ok(mut entries) => assert!(
            entries.next().is_none(),
            "Ephemeral lifetime must leave its identity folder empty"
        ),
        Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::NotFound),
    }
}
