// codechi:test zit
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use super::EstateCatalog;
use super::EstateCatalogError;
use super::test_support::*;

fn inside(home: &Path, path: &str) -> Result<(), EstateCatalogError> {
    Err(EstateCatalogError::InsideInstallTree { path: home.join(path), tree: home.join(".mootx01") })
}

#[test]
fn refuse_inside_install_tree_of_refuses_the_tree_and_below_it() {
    let s = configuration();
    let home = s.dir.join("home");
    let bare = s.dir.join("bare");
    fs::create_dir_all(home.join(".mootx01")).unwrap();
    fs::create_dir_all(home.join("sub")).unwrap();
    fs::create_dir_all(home.join("\u{0301}d")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("/\u{0301}outside-scalar-separator", home.join(".mootx01/marked-link")).unwrap();
    fs::create_dir_all(&bare).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(home.join(".mootx01"), home.join("link")).unwrap();
    #[cfg(unix)]
    fs::create_dir_all(home.join(".mootx01/sub")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(home.join(".mootx01/sub"), home.join("link3")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(home.join(".mootx01/absent_a"), home.join("dangle_abs")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(".mootx01/absent_r", home.join("dangle_rel")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(home.join("elsewhere-absent"), home.join("dangle_out")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("loop", home.join("loop")).unwrap();
    let fold_refuses = cfg!(any(target_os = "macos", windows));
    #[cfg(windows)]
    let c_home = PathBuf::from(r"C:\Users\moot");
    #[cfg(windows)]
    let unc_home = PathBuf::from(r"\\server\share\moot");
    let mut rows: Vec<(&str, PathBuf, Option<&Path>, Result<(), EstateCatalogError>)> = vec![
        ("under the tree", home.join(".mootx01/db"), Some(home.as_path()), inside(&home, ".mootx01/db")),
        ("the tree itself", home.join(".mootx01"), Some(home.as_path()), inside(&home, ".mootx01")),
        ("trailing separator", PathBuf::from(format!("{}/.mootx01/db/", home.display())), Some(home.as_path()), inside(&home, ".mootx01/db")),
        ("under an absent tree", bare.join(".mootx01/db"), Some(bare.as_path()), inside(&bare, ".mootx01/db")),
        ("sibling", home.join(".mootx01-other/db"), Some(home.as_path()), Ok(())),
        ("outside", s.dir.join("elsewhere/db"), Some(home.as_path()), Ok(())),
        ("dot-dot through an absent part", home.join("sub/nope/../../.mootx01/db"), Some(home.as_path()), inside(&home, ".mootx01/db")),
        ("existing marked component", home.join("\u{0301}d/nope/../../.mootx01/z"), Some(home.as_path()), inside(&home, ".mootx01/z")),
        ("other case", home.join(".MOOTX01/db"), Some(home.as_path()),
         if fold_refuses { inside(&home, ".MOOTX01/db") } else { Ok(()) }),
    ];
    #[cfg(unix)]
    rows.push(("absolute link target", home.join(".mootx01/marked-link/db"), Some(home.as_path()), Ok(())));
    #[cfg(unix)]
    rows.push(("through a link to the tree", home.join("link/db"), Some(home.as_path()), inside(&home, "link/db")));
    #[cfg(unix)]
    rows.push(("dot-dot after a link into the tree", home.join("link3/../db"), Some(home.as_path()), inside(&home, "db")));
    #[cfg(unix)]
    rows.extend([
        ("dangling link into the tree", home.join("dangle_abs/db"), Some(home.as_path()), inside(&home, "dangle_abs/db")),
        ("dangling relative link into the tree", home.join("dangle_rel/db"), Some(home.as_path()), inside(&home, "dangle_rel/db")),
        ("dangling link outside the tree", home.join("dangle_out/db"), Some(home.as_path()), Ok(())),
        ("self-loop link", home.join("loop/db"), Some(home.as_path()), Ok(())),
    ]);
    #[cfg(windows)]
    rows.extend([
        ("backslashes", PathBuf::from(format!("{}\\.mootx01\\db", home.display())), Some(home.as_path()), inside(&home, ".mootx01/db")),
        ("mixed separators", PathBuf::from(format!("{}\\.mootx01/db", home.display())), Some(home.as_path()), inside(&home, ".mootx01/db")),
        ("other case with backslashes", PathBuf::from(format!("{}\\.MOOTX01\\db", home.display())), Some(home.as_path()), inside(&home, ".MOOTX01/db")),
        ("other drive", PathBuf::from(r"D:\Users\moot\.mootx01\db"), Some(c_home.as_path()), Ok(())),
        ("backslash dot-dot", PathBuf::from(format!("{}\\sub\\..\\.mootx01\\db", home.display())), Some(home.as_path()), inside(&home, ".mootx01/db")),
        ("UNC home", PathBuf::from(r"\\server\share\moot\.mootx01\db"), Some(unc_home.as_path()), inside(&unc_home, ".mootx01/db")),
        ("UNC sibling", PathBuf::from(r"\\server\share\moot\.mootx01-other\db"), Some(unc_home.as_path()), Ok(())),
    ]);
    let failures: Vec<String> = rows.iter()
        .filter_map(|(name, path, home, expected)| {
            let actual = EstateCatalog::refuse_inside_install_tree_of(path, *home);
            (actual != *expected).then(|| format!("{name}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[cfg(unix)]
#[test]
fn pick_install_tree_home_rows() {
    use std::ffi::OsStr;

    let rows: Vec<(&str, Option<&OsStr>, bool, PathBuf)> = vec![
        ("unset", None, false, PathBuf::from("/passwd/home")),
        ("empty", Some(OsStr::new("")), false, PathBuf::from("/passwd/home")),
        ("relative", Some(OsStr::new("relhome")), false, PathBuf::from("/passwd/home")),
        ("absolute", Some(OsStr::new("/env/home")), false, PathBuf::from("/env/home")),
        ("absolute combining mark", Some(OsStr::new("/\u{0301}home")), false, PathBuf::from("/\u{0301}home")),
        ("sandboxed absolute", Some(OsStr::new("/env/home")), true, PathBuf::from("/passwd/home")),
    ];
    let failures: Vec<String> = rows.iter()
        .filter_map(|(name, environment, sandboxed, expected)| {
            let actual = EstateCatalog::pick_install_tree_home(*environment, *sandboxed, Some(PathBuf::from("/passwd/home")));
            (actual.as_ref() != Some(expected)).then(|| format!("{name}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[cfg(unix)]
#[test]
fn install_tree_rows() {
    let rows: Vec<(&str, Option<PathBuf>)> = vec![
        ("/home/moot", Some(PathBuf::from("/home/moot/.mootx01"))),
        ("/\u{0301}home/moot", Some(PathBuf::from("/\u{0301}home/moot/.mootx01"))),
        ("relhome", None),
    ];
    let failures: Vec<String> = rows.iter()
        .filter_map(|(home, expected)| {
            let actual = EstateCatalog::install_tree_of(Some(Path::new(home)));
            (&actual != expected).then(|| format!("{home}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[cfg(windows)]
#[test]
fn pick_install_tree_home_rows() {
    use std::ffi::OsStr;

    let rows: Vec<(&str, Option<&OsStr>, bool, PathBuf)> = vec![
        ("unset", None, false, PathBuf::from(r"C:\passwd\home")),
        ("empty", Some(OsStr::new("")), false, PathBuf::from(r"C:\passwd\home")),
        ("relative", Some(OsStr::new("relhome")), false, PathBuf::from(r"C:\passwd\home")),
        ("absolute", Some(OsStr::new(r"C:\env\home")), false, PathBuf::from(r"C:\env\home")),
        ("forward-slash drive", Some(OsStr::new("c:/env/home")), false, PathBuf::from("c:/env/home")),
    ];
    let failures: Vec<String> = rows.iter()
        .filter_map(|(name, environment, sandboxed, expected)| {
            let actual = EstateCatalog::pick_install_tree_home(*environment, *sandboxed, Some(PathBuf::from(r"C:\passwd\home")));
            (actual.as_ref() != Some(expected)).then(|| format!("{name}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn inside_install_tree_display_names_path_and_tree() {
    let error = EstateCatalogError::InsideInstallTree {
        path: PathBuf::from("/home/moot/.mootx01/db"), tree: PathBuf::from("/home/moot/.mootx01"),
    };
    assert_eq!(error.to_string(),
               "refused: /home/moot/.mootx01/db is inside /home/moot/.mootx01, which uninstall removes; choose a path outside it");
}
