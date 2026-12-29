// codechi:test rit
/// REAL-PATH gate: a fresh estate opened through `new_sqlite_for_maintenance_with_report_at`
/// (the path the upgrade command uses) must contain zero drawers — the
/// default wings must NOT be seeded at open. Upgrade is a migration vehicle;
/// it converges existing content and creates none.
#[test]
fn maintenance_open_creates_no_default_wings() {
    let tmpdir = tempfile::tempdir().expect("tempdir");
    let estate_path = tmpdir.path().join("estate.sqlite").display().to_string();

    let reg = aria_mcp::estate_registry::EstateRegistry::new_sqlite_for_maintenance_with_report_at(
        &estate_path,
        "aria-mcp-default",
        1_700_000_000_123,
    )
    .expect("maintenance open").0;
    let handle = reg.default.handle.clone();
    let coord = reg.coord.lock().expect("coordinator lock");

    let drawers = coord.all_drawers(&handle).expect("all_drawers");
    assert_eq!(
        drawers.len(),
        0,
        "maintenance open must create zero drawers; found {}: {:?}",
        drawers.len(),
        drawers.iter().map(|d| d.content.as_str()).collect::<Vec<_>>()
    );
}

/// Guard the boundary in the other direction: the regular `new_sqlite` open
/// (used by `serve`) still seeds the default wings. This test confirms that
/// fixing the upgrade path did not silently break the serve path.
#[test]
fn regular_open_seeds_default_wings() {
    let tmpdir = tempfile::tempdir().expect("tempdir");
    // The registry's regular open federates: with an identity folder it writes
    // <estate_id>.key under the configuration directory. Keep that in the
    // tempdir, and reset the override with the guard when the test ends.
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(
        tmpdir.path().to_path_buf(),
    ));
    let _reset = crate::test_support::ConfigurationOverrideReset;
    let estate_path = tmpdir.path().join("estate.sqlite").display().to_string();

    let reg = aria_mcp::estate_registry::EstateRegistry::new_sqlite(
        &estate_path,
        "aria-mcp-default",
    )
    .expect("regular open");
    let handle = reg.default.handle.clone();
    let coord = reg.coord.lock().expect("coordinator lock");

    let drawers = coord.all_drawers(&handle).expect("all_drawers");
    assert!(
        !drawers.is_empty(),
        "regular (serve) open must seed default wings but found zero drawers"
    );
}
