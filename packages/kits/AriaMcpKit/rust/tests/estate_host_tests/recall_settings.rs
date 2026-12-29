// codechi:test rit
//! A mount host leaves the default estate's recall settings untouched (T9).

use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::EstateRegistry;
use corpus_kit::encoder::CrossEncoderEffort;
use genius_locus_kit::recall_settings::RecallSettings;

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;

use super::support::NOW;

// ---------------------------------------------------------------------------
// T9: settings untouched. A mount host starts and stops, and the default's
// recall settings are unchanged. The coordinator still reads them from the
// default's rows, and the mount's own rows (which hold a different effort)
// are never installed.
// ---------------------------------------------------------------------------

#[test]
fn t09_mount_host_start_and_stop_leave_the_default_recall_settings_untouched() {
    let registry = EstateRegistry::new_inmemory();
    let default_table = registry
        .coord
        .lock()
        .unwrap()
        .preference_table(&registry.default.handle)
        .expect("the default estate must have a preference table");
    RecallSettings::write_effort(CrossEncoderEffort::High, &default_table, NOW)
        .expect("the default effort must persist");
    aria_mcp::runtime::install_recall_settings(&registry);
    let before = registry.coord.lock().unwrap().recall_settings();
    assert_eq!(
        before.effort,
        Some(CrossEncoderEffort::High),
        "precondition: the default's settings are installed at High"
    );

    let mount = open_transient_mount(&registry);
    let mount_table = registry
        .coord
        .lock()
        .unwrap()
        .preference_table(&mount.handle)
        .expect("the mount must have a preference table");
    RecallSettings::write_effort(CrossEncoderEffort::Ultra, &mount_table, NOW)
        .expect("the mount's effort must persist");
    assert_eq!(
        RecallSettings::read(&mount_table).expect("the mount's rows must read").effort,
        Some(CrossEncoderEffort::Ultra),
        "precondition: the mount's own effort differs from the default's"
    );

    let (_pool, config) = hermetic_config(EstateHostOwnership::Host);
    let mut host = EstateHost::new(mount, config);
    host.start().expect("the mount host must start");
    host.stop();

    let coord = registry.coord.lock().unwrap();
    assert_eq!(
        coord.recall_settings(),
        before,
        "a mount host must not change the installed recall settings"
    );
    assert_eq!(
        coord.persisted_recall_settings().expect("the installed estate's rows must read"),
        Some(before),
        "the recall-settings slot must still point at the default's rows"
    );
}
