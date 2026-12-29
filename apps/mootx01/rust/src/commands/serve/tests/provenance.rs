// codechi:test zut
//! commands/serve/tests/provenance.rs — the runtime mount provenance tests.

/// A mount the serve applies keeps where it came from. A recorded name gives
/// `Recorded`; a `--mount` argument gives `CommandLine` with its 1-based position
/// among the `--mount` arguments as typed, so `main/` counts and `alpha/` is second. A
/// name both recorded and given gives `RecordedAndCommandLine` with that position.
#[test]
fn runtime_mount_provenance_preserves_applied_origin_and_original_position() {
    use aria_mcp::runtime::MountProvenance;
    let argv = ["main/", "alpha/", "alpha"].map(str::to_owned);
    assert_eq!(
        super::mount_provenance("alpha", &["alpha".to_owned()], &[]),
        Some(MountProvenance::Recorded { name: "alpha".to_owned() })
    );
    assert_eq!(
        super::mount_provenance("alpha", &[], &argv),
        Some(MountProvenance::CommandLine { argument: "alpha/".to_owned(), position: 2 })
    );
    assert_eq!(
        super::mount_provenance("alpha", &["alpha".to_owned()], &argv),
        Some(MountProvenance::RecordedAndCommandLine {
            name: "alpha".to_owned(),
            argument: "alpha/".to_owned(),
            position: 2,
        })
    );
}

/// A mount that no applied name and no `--mount` argument names has no origin, and
/// the origin is not invented: an argument that names another mount does not count.
#[test]
fn runtime_mount_provenance_is_none_without_an_origin() {
    assert_eq!(super::mount_provenance("alpha", &[], &[]), None);
    assert_eq!(super::mount_provenance("alpha", &["work".to_owned()], &["work".to_owned()]), None);
}
