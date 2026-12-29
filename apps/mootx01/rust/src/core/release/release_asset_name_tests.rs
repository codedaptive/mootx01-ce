// codechi:test zut
use super::*;

#[test]
fn release_asset_name_by_platform() {
    let rows = [
        ("1.2.3", "windows", "x86_64", "mootx01-1.2.3-windows-x86_64.zip"),
        ("1.2.3", "linux", "x86_64", "mootx01-1.2.3-linux-x86_64.tar.gz"),
        ("1.2.3", "macos", "arm64", "mootx01-1.2.3-macos-arm64.tar.gz"),
    ];
    for (version, os, arch, expected) in rows {
        assert_eq!(release_asset_name(version, os, arch), expected, "{os}/{arch}");
    }
}
