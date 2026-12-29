use corpus_kit_schema_migrations::legacy_profiles::{legacy_attached_profile, legacy_standalone_profile};

#[test]
fn legacy_profile_ladders_end_at_their_version() {
    let standalone_version = if cfg!(feature = "standalone-passages") { 21 } else { 20 };
    #[allow(unused_mut)] // Only the passages build adds the passage-indexed profile.
    let mut profiles = vec![
        ("attached", legacy_attached_profile(), 17),
        ("standalone", legacy_standalone_profile(false), standalone_version),
    ];
    #[cfg(feature = "standalone-passages")]
    profiles.push(("standalone with passages", legacy_standalone_profile(true), 21));

    for (name, profile, expected) in profiles {
        assert_eq!(profile.version, expected, "{name}: declared version");
        assert_eq!(profile.migrations.last().map(|step| step.to_version), Some(expected), "{name}: ladder end");
        for step in &profile.migrations {
            assert_eq!(step.to_version, step.from_version + 1, "{name}: step");
        }
        for pair in profile.migrations.windows(2) {
            assert_eq!(pair[0].to_version, pair[1].from_version, "{name}: gap or duplicate");
        }
    }
}
