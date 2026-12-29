// installed_share_tests.rs — the installed-share resolver's own rules.

use moot_product_identity::installed_share::{install_dir, model_search_dirs, models_dir, mootai_executable, share_dir};
use crate::scratch_dir::tmp_dir;
use std::path::{Path, PathBuf};

fn executable(path: &Path) -> PathBuf {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"x").unwrap();
    path.to_path_buf()
}

#[cfg(unix)]
#[test]
fn an_existing_literal_tmp_executable_preserves_the_canonical_install_directory() {
    let root = crate::scratch_dir::tmp_dir_in(Path::new("/tmp"), "installed-share-literal-tmp");
    let cli = executable(&root.join("bin/mootx01"));
    let bundled = executable(&root.join("bin/Host.app/Contents/MacOS/host"));
    let actual = install_dir(&cli);
    let bundled_actual = install_dir(&bundled);
    #[cfg(target_os = "macos")]
    {
        let expected = format!("/private/tmp/{}/bin", root.file_name().unwrap().to_str().unwrap());
        assert_eq!(actual.to_str().unwrap(), expected);
        assert_eq!(bundled_actual.to_str().unwrap(), expected);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let expected = root.canonicalize().unwrap().join("bin");
        assert_eq!(actual, expected);
        assert_eq!(bundled_actual, expected);
    }
}

/// A launcher link in another directory (the `~/.local/bin/mootx01` shape)
/// answers the placed binary's share, never the link's: a model planted
/// beside the link is not a candidate.
#[cfg(unix)]
#[test]
fn a_link_to_the_placed_binary_answers_the_placed_share() {
    let base = tmp_dir("installed-share-link");
    let root = base.canonicalize().unwrap();
    let placed = executable(&root.join("home/.mootx01/bin/mootx01"));
    let launcher = root.join("home/.local/bin/mootx01");
    std::fs::create_dir_all(launcher.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&placed, &launcher).unwrap();
    std::fs::create_dir_all(root.join("home/.local/share/mootx01/models/m")).unwrap();

    let actual = share_dir(&launcher);
    let dirs = model_search_dirs("m", &root.join("config"), Some(&launcher));
    assert_eq!(actual, root.join("home/.mootx01/share/mootx01"));
    assert_eq!(dirs.last().unwrap(), &root.join("home/.mootx01/share/mootx01/models/m"));
}

/// An executable inside an app bundle belongs to the directory holding the
/// bundle; any other executable to its own directory.
#[test]
fn a_bundle_executable_belongs_to_the_directory_holding_the_bundle() {
    let base = tmp_dir("installed-share-bundle");
    let root = base.canonicalize().unwrap();
    let cli = executable(&root.join("bin/mootx01"));
    let bundled = executable(&root.join("bin/Mootx01DaemonProvider.app/Contents/MacOS/Mootx01DaemonProvider"));
    let not_a_bundle = executable(&root.join("bin/Plain/Contents/MacOS/tool"));
    let cli_actual = install_dir(&cli);
    let bundled_actual = install_dir(&bundled);
    let models_actual = models_dir(&bundled);
    let plain_actual = install_dir(&not_a_bundle);
    assert_eq!(cli_actual, root.join("bin"));
    assert_eq!(bundled_actual, root.join("bin"));
    assert_eq!(models_actual, root.join("share/mootx01/models"));
    assert_eq!(plain_actual, root.join("bin/Plain/Contents/MacOS"));
}

/// The CLI and the daemon provider bundle start the same mootai, beside the
/// CLI in the install directory.
#[test]
fn the_cli_and_the_bundled_daemon_provider_resolve_the_same_mootai() {
    let base = tmp_dir("installed-share-mootai");
    let root = base.canonicalize().unwrap();
    let cli = executable(&root.join("bin/mootx01"));
    let bundled = executable(&root.join("bin/Mootx01DaemonProvider.app/Contents/MacOS/Mootx01DaemonProvider"));
    let expected = root.join("bin").join(if cfg!(windows) { "mootai.exe" } else { "mootai" });
    let cli_actual = mootai_executable(&cli);
    let bundled_actual = mootai_executable(&bundled);
    assert_eq!(cli_actual, expected);
    assert_eq!(bundled_actual, expected);
}

/// R-215: an existing relative input resolves its link before any `..` is folded.
#[cfg(unix)]
#[test]
fn an_existing_relative_input_resolves_its_link_before_folding_dot_dot() {
    let base = tmp_dir("installed-share-relative-link");
    let root = base.canonicalize().unwrap();
    std::fs::create_dir_all(root.join("b/sub")).unwrap();
    executable(&root.join("b/x/mootx01"));
    std::fs::create_dir_all(root.join("a")).unwrap();
    std::os::unix::fs::symlink(root.join("b/sub"), root.join("a/link")).unwrap();
    let folded_parent_exists = root.join("a/x").exists();
    let cwd = std::fs::canonicalize(std::env::current_dir().unwrap()).unwrap();
    let depth = cwd.components().filter(|c| matches!(c, std::path::Component::Normal(_))).count();
    let rooted = root.strip_prefix("/").unwrap();
    let input = PathBuf::from(format!("{}{}/a/link/../x/mootx01", "../".repeat(depth), rooted.display()));
    let actual = install_dir(&input);
    assert!(!folded_parent_exists);
    assert!(!input.is_absolute());
    assert_eq!(actual, root.join("b/x"));
}
