//! Setup: the registration and rename scenarios shared by every backend.

use super::*;

// ─────────────────────────────────────────────────────────────────
// Scenarios shared by every backend
// ─────────────────────────────────────────────────────────────────

/// Registration refused on an empty estate: nothing is created and no ledger row is written.
pub(super) fn registration_refused_on_empty(storage: &dyn Storage) {
    for bad in REFUSED_KIT_IDS {
        assert_refused(storage.open(&base_v1(bad)), format!("open {bad:?}"));
        assert_empty(storage, format!("open {bad:?}"));
        assert_refused(
            storage.open_existing(&SchemaDeclaration::new(bad, 0, base_tables())),
            format!("open_existing {bad:?}"),
        );
        assert_empty(storage, format!("open_existing {bad:?}"));
        assert_refused(storage.migrate(&base_v1(bad)), format!("migrate {bad:?}"));
        assert_empty(storage, format!("migrate {bad:?}"));
    }
}

/// Registration refused on a populated estate: a refused call changes no ledger
/// row, table, decoded row or notification.
pub(super) fn registration_refused_on_populated(storage: &dyn Storage) {
    populate(storage);
    let feed = change_feed(storage, "drawers");
    for bad in REFUSED_KIT_IDS {
        let kits = [OLD_KIT, NEW_KIT, bad];
        let before = snapshot_state(storage, &kits, "drawers");
        assert_refused(storage.open(&base_v2(bad)), format!("open {bad:?}"));
        assert_refused(
            storage.open_existing(&SchemaDeclaration::new(bad, 0, base_tables())),
            format!("open_existing {bad:?}"),
        );
        assert_refused(storage.migrate(&base_v2(bad)), format!("migrate {bad:?}"));
        assert_eq!(
            snapshot_state(storage, &kits, "drawers"),
            before,
            "refused registrations of {bad:?} changed the estate"
        );
    }
    assert!(
        matches!(feed.try_recv(), Err(TryRecvError::Empty)),
        "a refused registration emitted a change"
    );
    feed_is_live(storage, &feed);
}

/// Rename refused on an empty estate, with both IDs invalid, the new ID absent, and the old ID absent.
pub(super) fn rename_refused_on_empty(storage: &dyn Storage) {
    for bad in REFUSED_KIT_IDS {
        assert_rename_refused(storage, bad, bad);
        assert_rename_refused(storage, bad, NEW_KIT);
        assert_rename_refused(storage, OLD_KIT, bad);
        assert_empty(storage, format!("rename involving {bad:?}"));
    }
}

/// Rename refused on a populated estate. First the target is absent; then the
/// target exists, so an invalid old ID with an existing target must still refuse
/// rather than report NoRow.
pub(super) fn rename_refused_on_populated(storage: &dyn Storage) {
    populate(storage);
    let feed = change_feed(storage, "drawers");
    for bad in REFUSED_KIT_IDS {
        let kits = [OLD_KIT, NEW_KIT, bad];
        let before = snapshot_state(storage, &kits, "drawers");
        assert_rename_refused(storage, bad, NEW_KIT);
        assert_rename_refused(storage, OLD_KIT, bad);
        assert_rename_refused(storage, bad, bad);
        assert_eq!(
            snapshot_state(storage, &kits, "drawers"),
            before,
            "refused renames involving {bad:?} changed the estate"
        );
    }
    storage
        .open(&SchemaDeclaration::new(NEW_KIT, 2, vec![]))
        .expect("open NewKit v2 with no tables");
    for bad in REFUSED_KIT_IDS {
        let kits = [OLD_KIT, NEW_KIT, bad];
        let before = snapshot_state(storage, &kits, "drawers");
        assert_rename_refused(storage, bad, NEW_KIT);
        assert_rename_refused(storage, bad, OLD_KIT);
        assert_rename_refused(storage, NEW_KIT, bad);
        assert_eq!(
            snapshot_state(storage, &kits, "drawers"),
            before,
            "refused renames involving {bad:?} with an existing target changed the estate"
        );
    }
    assert!(
        matches!(feed.try_recv(), Err(TryRecvError::Empty)),
        "a refused rename emitted a change"
    );
    feed_is_live(storage, &feed);
}

/// The SQL identifier walk runs before the kit-ID check: an invalid table name is
/// the payload, whatever the kit ID.
pub(super) fn sql_walk_precedes_kit_id(storage: &dyn Storage) {
    let declared = SchemaDeclaration::new("a b", 1, vec![uuid_table("bad-name")]);
    let expected = StorageError::InvalidIdentifier { name: "bad-name".to_string() };
    assert_eq!(storage.open(&declared), Err(expected.clone()), "open must name the table");
    assert_eq!(
        storage.open_existing(&declared),
        Err(expected.clone()),
        "open_existing must name the table"
    );
    assert_eq!(storage.migrate(&declared), Err(expected), "migrate must name the table");
    assert_empty(storage, "a refused table name".to_string());
}

/// Every accepted ID registers, renames to a target, and reports the NoRow and
/// Conflict outcomes for its own rows.
pub(super) fn accepted_ids_register_and_rename(storage: &dyn Storage) {
    for kit in accepted_kit_ids() {
        let target = format!("{kit}~");
        storage
            .open(&SchemaDeclaration::new(kit.as_str(), 1, vec![]))
            .expect("an accepted kit ID registers");
        assert_eq!(
            storage.rename_schema_kit(&kit, &target),
            Ok(SchemaKitRenameOutcome::Renamed { version: 1 }),
            "an accepted ID renames to a fresh target"
        );
        assert_eq!(storage.current_schema_version_for(&target), Ok(1));
        assert_eq!(storage.current_schema_version_for(&kit), Ok(0));
        assert_eq!(
            storage.rename_schema_kit(&kit, &target),
            Ok(SchemaKitRenameOutcome::NoRow),
            "the old ID has no row after its rename"
        );
        storage
            .open(&SchemaDeclaration::new(kit.as_str(), 1, vec![]))
            .expect("the accepted kit ID registers again");
        assert_eq!(
            storage.rename_schema_kit(&kit, &target),
            Ok(SchemaKitRenameOutcome::Conflict { old_version: 1, new_version: 1 }),
            "rows under both IDs are a conflict"
        );
    }
}
