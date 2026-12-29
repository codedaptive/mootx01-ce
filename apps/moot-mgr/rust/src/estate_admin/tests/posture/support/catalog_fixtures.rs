// The catalog fixtures the posture tests read: the record named `default` in a given state,
// and a catalog with a second estate active.

use genius_locus_kit::estate_catalog::{
    EstateBackend, EstateCatalog, EstateManifest, EstateManifestEncryption, EstateRecord,
};
use genius_locus_kit::estate_format::EstateFormatVersion;

/// The `created` stamp written into every fixture manifest. The catalog never reads the clock.
const CREATED: &str = "2026-10-28T00:00:00Z";

/// What the default estate's record holds at the catalog seam.
#[derive(Clone, Copy)]
pub(crate) enum CatalogState {
    /// A readable estate.json that says encrypted.
    Encrypted,
    /// A readable estate.json that says plaintext.
    Plaintext,
    Off,
    /// A catalog whose record named `default` has no estate.json.
    NoManifest,
}

/// The catalog's record named `default` (S-222: the default estate is the record of that
/// name, not the active one). `EstateCatalog::create` makes it on a first run.
fn default_record(catalog: &EstateCatalog) -> &EstateRecord {
    catalog
        .record_named(EstateCatalog::DEFAULT_NAME)
        .expect("the catalog has a record named default")
}

/// Write `record`'s estate.json with the kit's own writer, declaring `encryption`.
fn write_manifest_for(record: &EstateRecord, encryption: EstateManifestEncryption) {
    let manifest =
        EstateManifest::new(record.name.clone(), 1, EstateFormatVersion::CURRENT, encryption, CREATED);
    EstateCatalog::write_manifest(&manifest, record)
        .unwrap_or_else(|e| panic!("write the manifest of {}: {e:?}", record.name));
}

/// Create the catalog at the seam and write the default estate's manifest with the kit's own
/// writer, in the state asked for. `NoCatalog` is not a state here: a test that wants no
/// catalog file simply does not call this.
pub(crate) fn write_default_estate(state: CatalogState) {
    let catalog = EstateCatalog::create().expect("create the estate catalog");
    let encryption = match state {
        CatalogState::Encrypted => EstateManifestEncryption::Encrypted,
        CatalogState::Plaintext => EstateManifestEncryption::Plaintext,
        CatalogState::Off => EstateManifestEncryption::Off,
        CatalogState::NoManifest => return,
    };
    write_manifest_for(default_record(&catalog), encryption);
}

/// The name of the second registered estate in the S-222 fixtures.
const OTHER_NAME: &str = "other";

/// A catalog in which a second registered estate, `other`, is ACTIVE (index zero) and declares
/// `other`. `default` is the declaration of the record named `default`; None removes that
/// record, so the catalog has no record named `default` at all.
///
/// Built only with the kit's public calls: `create` (the record named default), `register`
/// (appends `other`), `activate` (moves `other` to index zero) and `remove` (refuses only the
/// active record, so `default` can go once `other` is active). No catalog file is hand-written.
pub(crate) fn write_catalog_with_other_estate_active(
    default: Option<EstateManifestEncryption>,
    other: EstateManifestEncryption,
) {
    let mut catalog = EstateCatalog::create().expect("create the estate catalog");
    if let Some(encryption) = default {
        write_manifest_for(default_record(&catalog), encryption);
    }
    let directory = catalog.directory_for_bare_name(OTHER_NAME);
    catalog
        .register(OTHER_NAME, &directory, EstateBackend::Sqlite)
        .expect("register the other estate");
    write_manifest_for(
        catalog.record_named(OTHER_NAME).expect("the other estate is registered"),
        other,
    );
    catalog.activate(OTHER_NAME).expect("make the other estate active");
    if default.is_none() {
        catalog.remove(EstateCatalog::DEFAULT_NAME).expect("remove the record named default");
    }

    // The fixture is what it claims, read back through the kit as the posture reads it.
    let loaded = EstateCatalog::load().expect("load the fixture catalog");
    assert_eq!(loaded.active().name, OTHER_NAME, "the other estate is active (index zero)");
    assert_eq!(
        loaded.record_named(EstateCatalog::DEFAULT_NAME).is_some(),
        default.is_some(),
        "the record named default is present exactly when the fixture asks for it"
    );
}
