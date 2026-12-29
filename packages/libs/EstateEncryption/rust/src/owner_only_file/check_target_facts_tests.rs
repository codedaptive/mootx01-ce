// codechi:test zut
use super::check_target_facts::{check_target_facts, TargetFacts};
use crate::OwnerOnlyTargetError;

fn check_paths(named: &str, final_path: &str) -> Result<(), OwnerOnlyTargetError> {
    let named = named.encode_utf16().collect::<Vec<u16>>();
    let final_path = final_path.encode_utf16().collect::<Vec<u16>>();
    check_target_facts(&TargetFacts {
        attributes: 0,
        number_of_links: 1,
        named_path: &named,
        final_path: &final_path,
        owner_is_current_user: true,
        volume_flags: 0x8,
    })
}

#[test]
fn single_link_with_passing_facts_is_accepted() {
    let path = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let facts = TargetFacts {
        attributes: 0,
        number_of_links: 1,
        named_path: &path,
        final_path: &path,
        owner_is_current_user: true,
        volume_flags: 0x8,
    };
    assert!(check_target_facts(&facts).is_ok());
}

#[test]
fn multiple_links_with_passing_facts_are_redirected() {
    let path = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let facts = TargetFacts {
        attributes: 0,
        number_of_links: 2,
        named_path: &path,
        final_path: &path,
        owner_is_current_user: true,
        volume_flags: 0x8,
    };
    assert!(matches!(check_target_facts(&facts), Err(OwnerOnlyTargetError::Redirected)));
}

#[test]
fn multiple_links_are_redirected_before_volume_and_owner_failures() {
    let path = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let facts = TargetFacts {
        attributes: 0,
        number_of_links: 2,
        named_path: &path,
        final_path: &path,
        owner_is_current_user: false,
        volume_flags: 0,
    };
    assert!(matches!(check_target_facts(&facts), Err(OwnerOnlyTargetError::Redirected)));
}

#[test]
fn reparse_point_is_redirected_before_other_failures() {
    let named = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let other = r"\\?\C:\elsewhere\db.key".encode_utf16().collect::<Vec<u16>>();
    let result = check_target_facts(&TargetFacts {
        attributes: 0x400,
        number_of_links: 1,
        named_path: &named,
        final_path: &other,
        owner_is_current_user: false,
        volume_flags: 0,
    });
    assert!(matches!(result, Err(OwnerOnlyTargetError::Redirected)));
}

#[test]
fn reparse_point_at_the_named_path_is_redirected() {
    // A link opened as itself: the handle reports the path named, so only
    // the reparse attribute shows it.
    let path = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let result = check_target_facts(&TargetFacts {
        attributes: 0x400,
        number_of_links: 1,
        named_path: &path,
        final_path: &path,
        owner_is_current_user: true,
        volume_flags: 0x8,
    });
    assert!(matches!(result, Err(OwnerOnlyTargetError::Redirected)));
}

#[test]
fn different_path_is_redirected_before_owner_and_volume_failures() {
    let named = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let other = r"\\?\C:\elsewhere\db.key".encode_utf16().collect::<Vec<u16>>();
    let result = check_target_facts(&TargetFacts {
        attributes: 0,
        number_of_links: 1,
        named_path: &named,
        final_path: &other,
        owner_is_current_user: false,
        volume_flags: 0,
    });
    assert!(matches!(result, Err(OwnerOnlyTargetError::Redirected)));
}

#[test]
fn volume_without_access_lists_is_refused_before_foreign_owner() {
    // FAT and exFAT keep no owners, so the owner reads as another account's.
    let path = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let result = check_target_facts(&TargetFacts {
        attributes: 0,
        number_of_links: 1,
        named_path: &path,
        final_path: &path,
        owner_is_current_user: false,
        volume_flags: 0,
    });
    assert!(matches!(result, Err(OwnerOnlyTargetError::NoAccessLists)));
}

#[test]
fn foreign_owner_on_a_volume_with_access_lists_is_refused() {
    let path = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let result = check_target_facts(&TargetFacts {
        attributes: 0,
        number_of_links: 1,
        named_path: &path,
        final_path: &path,
        owner_is_current_user: false,
        volume_flags: 0x8,
    });
    assert!(matches!(result, Err(OwnerOnlyTargetError::NotOwnedByCurrentUser)));
}

#[test]
fn volume_without_access_lists_is_refused() {
    let path = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let result = check_target_facts(&TargetFacts {
        attributes: 0,
        number_of_links: 1,
        named_path: &path,
        final_path: &path,
        owner_is_current_user: true,
        volume_flags: 0,
    });
    assert!(matches!(result, Err(OwnerOnlyTargetError::NoAccessLists)));
}

#[test]
fn volume_accepts_access_list_bit_alongside_other_bits() {
    let path = r"\\?\C:\estates\db.key".encode_utf16().collect::<Vec<u16>>();
    let result = check_target_facts(&TargetFacts {
        attributes: 0,
        number_of_links: 1,
        named_path: &path,
        final_path: &path,
        owner_is_current_user: true,
        volume_flags: 0xffff_ffff,
    });
    assert!(result.is_ok());
}

#[test]
fn equal_paths_pass() {
    assert!(check_paths(r"\\?\C:\estates\a\db.key", r"\\?\C:\estates\a\db.key").is_ok());
}

#[test]
fn ascii_case_difference_passes() {
    assert!(check_paths(r"\\?\C:\ESTATES\a\DB.KEY", r"\\?\c:\estates\A\db.key").is_ok());
}

#[test]
fn one_trailing_backslash_on_either_side_passes() {
    assert!(check_paths(r"\\?\C:\estates\a\", r"\\?\C:\estates\a").is_ok());
    assert!(check_paths(r"\\?\C:\estates\a", r"\\?\C:\estates\a\").is_ok());
}

#[test]
fn identical_drive_roots_pass() {
    assert!(check_paths(r"\\?\C:\", r"\\?\C:\").is_ok());
}

#[test]
fn drive_root_backslash_is_not_ignored() {
    assert!(matches!(check_paths(r"\\?\C:\", r"\\?\C:"), Err(OwnerOnlyTargetError::Redirected)));
    assert!(matches!(check_paths(r"\\?\C:", r"\\?\C:\"), Err(OwnerOnlyTargetError::Redirected)));
}

#[test]
fn different_middle_component_is_redirected() {
    assert!(matches!(check_paths(r"\\?\C:\estates\a\db.key", r"\\?\C:\elsewhere\a\db.key"), Err(OwnerOnlyTargetError::Redirected)));
}

#[test]
fn non_ascii_case_difference_is_redirected() {
    assert!(matches!(check_paths(r"\\?\C:\estates\É\db.key", r"\\?\C:\estates\é\db.key"), Err(OwnerOnlyTargetError::Redirected)));
}

#[test]
fn equal_unc_paths_pass() {
    assert!(check_paths(r"\\?\UNC\server\share\estates\db.key", r"\\?\UNC\server\share\estates\db.key").is_ok());
}

#[test]
fn trailing_nul_is_not_ignored() {
    assert!(matches!(check_paths("\\\\?\\C:\\estates\\db.key\0", r"\\?\C:\estates\db.key"), Err(OwnerOnlyTargetError::Redirected)));
}
