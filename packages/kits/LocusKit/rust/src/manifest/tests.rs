// codechi:test zit
use super::*;

/// Every required key's `as_str` matches the spec's stored string.
#[test]
fn required_keys_raw_strings() {
    let pairs: &[(ManifestKey, &str)] = &[
        (ManifestKey::ManifestVersion, "manifest_version"),
        (ManifestKey::SchemaVersion, "schema_version"),
        (ManifestKey::EstateUUID, "estate_uuid"),
        (ManifestKey::EstateName, "estate_name"),
        (ManifestKey::OwnerIdentifier, "owner_identifier"),
        (ManifestKey::LatticeCitation, "lattice_citation"),
        (ManifestKey::FrameworkProfile, "framework_profile"),
        (
            ManifestKey::FrameworkProfileDefinition,
            "framework_profile_definition",
        ),
        (ManifestKey::ZoomWindowLow, "zoom_window_low"),
        (ManifestKey::ZoomWindowHigh, "zoom_window_high"),
        (ManifestKey::AccessPosture, "access_posture"),
        (ManifestKey::ProvenanceDefaults, "provenance_defaults"),
        (ManifestKey::ActiveStorageMode, "active_storage_mode"),
        (ManifestKey::TablesPresent, "tables_present"),
        (ManifestKey::CreatedAt, "created_at"),
        (ManifestKey::LastModified, "last_modified"),
        (ManifestKey::BitmapLayoutVersion, "bitmap_layout_version"),
        (
            ManifestKey::ProvenanceBitmapVersion,
            "provenance_bitmap_version",
        ),
    ];
    for (k, s) in pairs {
        assert_eq!(k.as_str(), *s, "as_str mismatch on {:?}", k);
    }
}

/// Every optional key's `as_str` matches the spec.
#[test]
fn optional_keys_raw_strings() {
    assert_eq!(
        ManifestKey::FederationGroupID.as_str(),
        "federation_group_id"
    );
    assert_eq!(
        ManifestKey::MiningPatternsHash.as_str(),
        "mining_patterns_hash"
    );
    assert_eq!(ManifestKey::TinyModelID.as_str(), "tiny_model_id");
    assert_eq!(
        ManifestKey::TinyModelTrainingCorpusSize.as_str(),
        "tiny_model_training_corpus_size"
    );
    assert_eq!(
        ManifestKey::OperationalBitmapLayouts.as_str(),
        "operational_bitmap_layouts"
    );
}

/// Round-trip every required and optional key.
#[test]
fn from_str_roundtrips_every_key() {
    for k in ManifestKey::REQUIRED
        .iter()
        .chain(ManifestKey::OPTIONAL.iter())
    {
        assert_eq!(ManifestKey::from_str(k.as_str()), Some(*k));
    }
}

/// Unknown key strings decode to None.
#[test]
fn from_str_returns_none_for_unknown() {
    assert_eq!(ManifestKey::from_str(""), None);
    assert_eq!(ManifestKey::from_str("future_unknown_key"), None);
    assert_eq!(ManifestKey::from_str("Manifest_Version"), None); // case sensitive
}

/// 18 required keys, 7 optional, 25 total. The `index_composition_policy`
/// row is not a key.
#[test]
fn key_counts() {
    assert_eq!(ManifestKey::REQUIRED.len(), 18);
    assert_eq!(ManifestKey::OPTIONAL.len(), 7);
    assert_eq!(ManifestKey::from_str("index_composition_policy"), None);
}

/// Required and optional sets are disjoint.
#[test]
fn required_and_optional_are_disjoint() {
    for r in ManifestKey::REQUIRED.iter() {
        for o in ManifestKey::OPTIONAL.iter() {
            assert_ne!(r, o, "{:?} appears in both required and optional", r);
        }
    }
}

/// ManifestValues can be constructed with the documented field set
/// and round-trips equality. This is a smoke test: read and write
/// semantics are not covered by it.
#[test]
fn manifest_values_construction_and_equality() {
    let mv = ManifestValues {
        manifest_version: "1".to_string(),
        schema_version: "1".to_string(),
        estate_uuid: "00000000-0000-0000-0000-000000000000".to_string(),
        estate_name: "test-estate".to_string(),
        owner_identifier: "alice@icloud.com".to_string(),
        lattice_citation: "UDC-2.0-2020".to_string(),
        framework_profile: "default".to_string(),
        framework_profile_definition: "{}".to_string(),
        zoom_window_low: -3,
        zoom_window_high: 3,
        access_posture: 0,
        provenance_defaults: 0,
        active_storage_mode: 1,
        tables_present: "drawers,tunnels,diary".to_string(),
        created_at: 1_700_000_000,
        last_modified: 1_700_000_000,
        bitmap_layout_version: "v1.0".to_string(),
        provenance_bitmap_version: "v1".to_string(),
        federation_group_id: None,
        mining_patterns_hash: None,
        tiny_model_id: None,
        tiny_model_training_corpus_size: None,
        operational_bitmap_layouts: None,
        ed25519_public_key: None,
        ed25519_private_key_wrapped: None,
    };
    let mv2 = mv.clone();
    assert_eq!(mv, mv2);
    assert_eq!(mv.bitmap_layout_version, "v1.0");
}
