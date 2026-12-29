// codechi:test zut
use super::long_path_form::long_path_form;
use super::redirected::redirected;

#[test]
fn drive_path_gets_verbatim_prefix() {
    assert_eq!(
        long_path_form(&r"C:\a\b".encode_utf16().collect::<Vec<u16>>()),
        r"\\?\C:\a\b".encode_utf16().collect::<Vec<u16>>()
    );
}

#[test]
fn unc_path_gets_verbatim_unc_prefix() {
    assert_eq!(
        long_path_form(&r"\\server\share\a".encode_utf16().collect::<Vec<u16>>()),
        r"\\?\UNC\server\share\a".encode_utf16().collect::<Vec<u16>>()
    );
}

#[test]
fn verbatim_drive_path_is_unchanged() {
    assert_eq!(
        long_path_form(&r"\\?\C:\a".encode_utf16().collect::<Vec<u16>>()),
        r"\\?\C:\a".encode_utf16().collect::<Vec<u16>>()
    );
}

#[test]
fn verbatim_unc_path_is_unchanged() {
    assert_eq!(
        long_path_form(&r"\\?\UNC\server\share\a".encode_utf16().collect::<Vec<u16>>()),
        r"\\?\UNC\server\share\a".encode_utf16().collect::<Vec<u16>>()
    );
}

#[test]
fn device_path_is_unchanged() {
    assert_eq!(
        long_path_form(&r"\\.\pipe\x".encode_utf16().collect::<Vec<u16>>()),
        r"\\.\pipe\x".encode_utf16().collect::<Vec<u16>>()
    );
}

#[test]
fn drive_path_matches_final_path() {
    assert!(!redirected(
        0,
        &long_path_form(&r"C:\a\b".encode_utf16().collect::<Vec<u16>>()),
        &r"\\?\C:\a\b".encode_utf16().collect::<Vec<u16>>()
    ));
}

#[test]
fn unc_path_matches_final_path() {
    assert!(!redirected(
        0,
        &long_path_form(&r"\\server\share\a".encode_utf16().collect::<Vec<u16>>()),
        &r"\\?\UNC\server\share\a".encode_utf16().collect::<Vec<u16>>()
    ));
}

#[test]
fn drive_letter_case_difference_matches_final_path() {
    assert!(!redirected(
        0,
        &long_path_form(&r"c:\a\b".encode_utf16().collect::<Vec<u16>>()),
        &r"\\?\C:\a\b".encode_utf16().collect::<Vec<u16>>()
    ));
}

#[test]
fn parent_component_difference_is_redirected() {
    assert!(redirected(
        0,
        &long_path_form(&r"C:\a\..\b".encode_utf16().collect::<Vec<u16>>()),
        &r"\\?\C:\b".encode_utf16().collect::<Vec<u16>>()
    ));
}
