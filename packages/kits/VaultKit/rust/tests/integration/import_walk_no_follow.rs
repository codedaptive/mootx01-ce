//! Import walk name filters and races on real vault files, including a FIFO made by `mkfifo`.

use crate::common::TempPath;
use vault_kit::test_seams::to_ir_before_read;

#[test]
fn walk_names_per_scalar() {
    let guard = TempPath::dir("vaultkit-import-names");
    let vault = guard.path().join("vault");
    std::fs::create_dir_all(vault.join(".\u{301}dir")).unwrap();
    for path in [
        "a.md", ".\u{301}hidden.md", ".\u{301}dir/inner.md", "\u{600}.md",
        "index.md.md", "log.md.md", "note.md\u{301}", "X.MD",
    ] {
        std::fs::write(vault.join(path), "body").unwrap();
    }

    // Skip leading-dot scalars, require a case-sensitive .md suffix, and skip index/log
    // after stripping all trailing .md suffixes; note keys lose one .md suffix.
    let notes = to_ir_before_read(&vault, None, &mut |_| {}).unwrap();
    let mut keys: Vec<_> = notes.iter().map(|note| note.stable_source_key.as_str()).collect();
    keys.sort();
    assert_eq!(keys, vec!["a", "\u{600}"]);
}

#[derive(Clone, Copy)]
enum Swap {
    None,
    #[cfg(unix)]
    OutsideSymlink,
    #[cfg(unix)]
    DanglingSymlink,
    #[cfg(unix)]
    Fifo,
}

fn import_walk_case(swap: Swap) {
    let guard = TempPath::dir("vaultkit-import-walk");
    let vault = guard.path().join("vault");
    std::fs::create_dir_all(vault.join("nested")).unwrap();
    std::fs::write(vault.join("safe.md"), "SAFE BODY").unwrap();
    std::fs::write(vault.join("nested/other.md"), "NESTED BODY").unwrap();
    std::fs::write(vault.join("swap.md"), "ORIGINAL BODY").unwrap();
    std::fs::write(guard.path().join("outside.md"), "OUTSIDE-SECRET").unwrap();

    let mut visited_swap = false;
    let result = to_ir_before_read(&vault, None, &mut |path| {
        if path != vault.join("swap.md") {
            return;
        }
        visited_swap = true;
        match swap {
            Swap::None => {}
            #[cfg(unix)]
            Swap::OutsideSymlink | Swap::DanglingSymlink => {
                std::fs::remove_file(path).unwrap();
                let target = match swap {
                    Swap::OutsideSymlink => "outside.md",
                    _ => "missing.md",
                };
                std::os::unix::fs::symlink(guard.path().join(target), path).unwrap();
            }
            #[cfg(unix)]
            Swap::Fifo => {
                std::fs::remove_file(path).unwrap();
                assert!(std::process::Command::new("mkfifo").arg(path).status().unwrap().success());
            }
        }
    });

    assert!(visited_swap, "the walk must reach the selected note");
    assert!(result.is_ok(), "the walk must skip swapped entries: {result:?}");
    let notes = result.unwrap();
    assert!(
        notes.iter().all(|note| !note.flattened_body().contains("OUTSIDE-SECRET")),
        "outside text must never be imported"
    );
    let actual: Vec<_> = notes
        .iter()
        .map(|note| (note.stable_source_key.as_str(), note.flattened_body()))
        .collect();
    let expected = match swap {
        Swap::None => vec![
            ("nested/other", "NESTED BODY".to_owned()),
            ("safe", "SAFE BODY".to_owned()),
            ("swap", "ORIGINAL BODY".to_owned()),
        ],
        #[cfg(unix)]
        _ => vec![
            ("nested/other", "NESTED BODY".to_owned()),
            ("safe", "SAFE BODY".to_owned()),
        ],
    };
    assert_eq!(actual, expected);
}

// Separate harness entries report each row even when another row fails.
macro_rules! import_walk_rows {
    ($( $(#[$attr:meta])* $name:ident => $swap:expr, )*) => {
        $(
            $(#[$attr])*
            #[test]
            fn $name() { import_walk_case($swap); }
        )*
    };
}

import_walk_rows! {
    plain_notes => Swap::None,
    #[cfg(unix)]
    outside_symlink => Swap::OutsideSymlink,
    #[cfg(unix)]
    dangling_symlink => Swap::DanglingSymlink,
    #[cfg(unix)]
    fifo => Swap::Fifo,
}
