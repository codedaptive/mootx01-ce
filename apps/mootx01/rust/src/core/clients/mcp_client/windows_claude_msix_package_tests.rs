// codechi:test zit
use super::*;
use crate::core::clients::test_support::tmp_home;

#[test]
fn msix_package_finder_matches_claude_prefix() {
    // The Microsoft Store build lives at
    // %LOCALAPPDATA%\Packages\Claude_<publisherHash>\... — the finder must
    // match by the `Claude_` package-family prefix and ignore unrelated
    // packages. (Portable: exercises the dir-scan logic on any host.)
    let home = tmp_home("msix");
    let localappdata = home.join("AppData").join("Local");
    std::fs::create_dir_all(localappdata.join("Packages").join("Other_abc")).unwrap();
    assert!(
        windows_claude_msix_package(&localappdata).is_none(),
        "no Claude_* package → None"
    );
    let pkg = localappdata.join("Packages").join("Claude_pzs8sxrjxfjjc");
    std::fs::create_dir_all(&pkg).unwrap();
    assert_eq!(
        windows_claude_msix_package(&localappdata).as_deref(),
        Some(pkg.as_path()),
        "Claude_* package must be found"
    );
}
