// codechi:test zit
//! Executable validation in the child constructor. Swift twin: `MootAIChildExecutableFileTests`.
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use super::super::{MootAIChild, MootAIChildLimits, MootAIFailure};

#[test]
fn init_accepts_only_an_executable_regular_file() {
    for (case, mode, accepted) in [
        ("directory0755", 0o755, false),
        ("regularFile0644", 0o644, false),
        ("regularFile0755", 0o755, true),
        ("symlinkToRegularFile0755", 0o755, true),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let file = directory.path().join("executable");
        if case == "directory0755" {
            fs::create_dir(&file).unwrap();
        } else {
            fs::write(&file, b"").unwrap();
        }
        fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
        let executable = if case == "symlinkToRegularFile0755" {
            let link = directory.path().join("link");
            symlink(&file, &link).unwrap();
            link
        } else {
            file
        };
        let result = MootAIChild::new(executable, vec!["serve".into()], MootAIChildLimits::default(), None);
        if accepted {
            assert!(result.is_ok(), "{case}: expected acceptance");
        } else {
            assert!(matches!(result, Err(MootAIFailure::Unavailable(ref message))
                if message == "mootai executable is unavailable"), "{case}: expected unavailable");
        }
    }
}
