//! A zero-length estate file is a new estate for the mount and the serve open, and
//! under the frozen posture it is refused exactly as an absent file is.

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::{EstateRegistry, FROZEN_SQLITE_FIRST_RUN_REFUSED};
use genius_locus_kit::estate_format::EstateFormatVersion;

use crate::scratch::ScratchDir;

use super::support::*;
use super::support_opens::*;

/// Puts this child process under the frozen posture. The posture is read from the
/// process environment on every open, so the variable is set before the open.
fn freeze_process() {
    std::env::set_var(EstatePosture::ENVIRONMENT_KEY, "1");
    assert!(
        EstatePosture::from_process_environment().is_frozen(),
        "precondition: the process is under the frozen posture"
    );
}

/// A zero-length estate file is a new estate for the mount and for the serve open
/// alike: each open admits it, stamps it at the current format and provisions the
/// default span encoder, as it does for an absent file. Each open is given its own
/// zero-length estate, so the two share no path.
#[test]
fn mount_and_serve_open_treat_a_zero_length_file_as_a_new_estate() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-and-serve-zero");
    setup(&scratch);

    let mount_zero = record_in(&scratch, "mount-zero");
    let mount_path = path_text(&mount_zero);
    std::fs::create_dir_all(&mount_zero.directory).expect("the estate directory is created");
    std::fs::write(&mount_path, b"").expect("the zero-length fixture is written");
    assert_eq!(
        std::fs::metadata(&mount_path).expect("the fixture exists").len(),
        0,
        "precondition: the estate file is zero bytes"
    );
    let mount_registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount(&mount_registry, &mount_zero);
    let provider = provisioned_provider(&mount);
    close_mount(&mount_registry, &mount);
    assert_eq!(stamp_of(&mount_path), Some(EstateFormatVersion::CURRENT));
    assert_eq!(
        provider.as_deref(),
        Some(DEFAULT_ENCODER),
        "a mount of a zero-length file provisions the default encoder, as it does for an absent file"
    );

    let serve_zero = record_in(&scratch, "serve-zero");
    let serve_path = path_text(&serve_zero);
    std::fs::create_dir_all(&serve_zero.directory).expect("the estate directory is created");
    std::fs::write(&serve_path, b"").expect("the zero-length fixture is written");
    assert_eq!(
        std::fs::metadata(&serve_path).expect("the fixture exists").len(),
        0,
        "precondition: the estate file is zero bytes"
    );
    let serve_registry = expect_serve_open(&serve_path);
    let provider = provisioned_provider(&serve_registry.default);
    drop(serve_registry);
    assert_eq!(stamp_of(&serve_path), Some(EstateFormatVersion::CURRENT));
    assert_eq!(
        provider.as_deref(),
        Some(DEFAULT_ENCODER),
        "a serve open of a zero-length file provisions the default encoder, as it does for an absent file"
    );
}

/// Under the frozen posture a zero-length file is refused exactly as an absent file
/// is, by the serve open and by the mount alike: each returns
/// `FROZEN_SQLITE_FIRST_RUN_REFUSED`, creates no file and changes none. In each
/// opening the absent file is refused first, as the control. Each case has its own
/// estate directory, so no two cases share a path.
#[test]
fn frozen_serve_open_and_mount_refuse_a_zero_length_file_as_they_refuse_an_absent_one() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("frozen-serve-mount-zero");
    setup(&scratch);
    freeze_process();

    let serve_absent = record_in(&scratch, "serve-absent");
    let serve_absent_path = path_text(&serve_absent);
    std::fs::create_dir_all(&serve_absent.directory).expect("the estate directory is created");
    assert!(!serve_absent.database_path().exists(), "precondition: the estate file is absent");
    assert_eq!(
        expect_serve_refusal(&serve_absent_path),
        FROZEN_SQLITE_FIRST_RUN_REFUSED,
        "a frozen serve open of an absent file is refused with the first-run refusal"
    );
    assert!(!serve_absent.database_path().exists(), "a refused frozen open creates no file");

    let serve_zero = record_in(&scratch, "serve-zero");
    let serve_zero_path = path_text(&serve_zero);
    std::fs::create_dir_all(&serve_zero.directory).expect("the estate directory is created");
    std::fs::write(&serve_zero_path, b"").expect("the zero-length fixture is written");
    let before = snapshot(&serve_zero.directory);
    assert_eq!(
        expect_serve_refusal(&serve_zero_path),
        FROZEN_SQLITE_FIRST_RUN_REFUSED,
        "a frozen serve open of a zero-length file is refused as an absent file is"
    );
    assert_untouched(&serve_zero.directory, &before);

    let registry = EstateRegistry::new_inmemory_bare();

    let mount_absent = record_in(&scratch, "mount-absent");
    assert!(!mount_absent.database_path().exists(), "precondition: the estate file is absent");
    assert_eq!(
        expect_mount_refusal(&registry, &mount_absent),
        FROZEN_SQLITE_FIRST_RUN_REFUSED,
        "a frozen mount of an absent file is refused with the first-run refusal"
    );
    assert!(!mount_absent.database_path().exists(), "a refused frozen mount creates no file");

    let mount_zero = record_in(&scratch, "mount-zero");
    let mount_zero_path = path_text(&mount_zero);
    std::fs::create_dir_all(&mount_zero.directory).expect("the estate directory is created");
    std::fs::write(&mount_zero_path, b"").expect("the zero-length fixture is written");
    let before = snapshot(&mount_zero.directory);
    assert_eq!(
        expect_mount_refusal(&registry, &mount_zero),
        FROZEN_SQLITE_FIRST_RUN_REFUSED,
        "a frozen mount of a zero-length file is refused as a mount of an absent file is"
    );
    assert_untouched(&mount_zero.directory, &before);
}
