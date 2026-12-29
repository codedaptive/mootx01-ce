// codechi:test zut
use super::path_style::PathStyle;

#[test]
fn host_uses_the_platform_path_style() {
    #[cfg(windows)]
    assert_eq!(PathStyle::host(), PathStyle::Windows);
    #[cfg(not(windows))]
    assert_eq!(PathStyle::host(), PathStyle::Posix);
}
