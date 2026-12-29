// codechi:test zit
use super::drain_mootai_absent_line;

const NO_EXE: &str = "mootx01 drain: could not resolve the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed";
const NO_MOOTAI: &str = "mootx01 drain: no mootai beside the current executable; recall compression stays off, and the lattice-score and fact-extraction lanes stay owed";

/// What sits beside the executable in a row's install directory. The rows
/// twin the Swift ones: mootai counts as present exactly when the child
/// launcher can start it (a regular file, symlinks followed, any exec bit).
enum Beside {
    Nothing,
    MootaiDirectory,
    #[cfg(unix)]
    MootaiWithMode(u32),
    /// A `mootai` symlink to a regular file with this mode elsewhere in the tempdir.
    #[cfg(unix)]
    MootaiSymlinkToMode(u32),
}

#[cfg(unix)]
fn write_with_mode(path: &std::path::Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, b"").expect("write file");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("chmod");
}

fn place(dir: &std::path::Path, beside: Beside) {
    let mootai = dir.join("mootai");
    match beside {
        Beside::Nothing => {}
        Beside::MootaiDirectory => std::fs::create_dir(&mootai).expect("mkdir mootai"),
        #[cfg(unix)]
        Beside::MootaiWithMode(mode) => write_with_mode(&mootai, mode),
        #[cfg(unix)]
        Beside::MootaiSymlinkToMode(mode) => {
            let target = dir.join("elsewhere").join("mootai-real");
            std::fs::create_dir(dir.join("elsewhere")).expect("mkdir elsewhere");
            write_with_mode(&target, mode);
            std::os::unix::fs::symlink(&target, &mootai).expect("symlink");
        }
    }
}

#[test]
fn drain_mootai_absent_line_names_what_stays_off_unless_an_executable_mootai_is_beside() {
    let rows: Vec<(&str, Option<Beside>, Option<&str>)> = vec![
        ("current_exe errs", None, Some(NO_EXE)),
        ("missing path", Some(Beside::Nothing), Some(NO_MOOTAI)),
        ("directory named mootai", Some(Beside::MootaiDirectory), Some(NO_MOOTAI)),
        #[cfg(unix)]
        ("regular non-executable 0o644", Some(Beside::MootaiWithMode(0o644)), Some(NO_MOOTAI)),
        #[cfg(unix)]
        ("regular executable 0o755", Some(Beside::MootaiWithMode(0o755)), None),
        #[cfg(unix)]
        ("group-exec-only 0o610", Some(Beside::MootaiWithMode(0o610)), None),
        #[cfg(unix)]
        ("symlink to regular 0o755", Some(Beside::MootaiSymlinkToMode(0o755)), None),
    ];
    for (name, beside, expected) in rows {
        let dir = tempfile::tempdir().expect("tempdir");
        let current_exe = match beside {
            None => Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no exe")),
            Some(beside) => {
                let exe = dir.path().join("mootx01");
                std::fs::write(&exe, b"").expect("write exe");
                place(dir.path(), beside);
                Ok(exe)
            }
        };
        assert_eq!(drain_mootai_absent_line(current_exe).as_deref(), expected, "row: {name}");
    }
}
