// codechi:test zut
use crate::owner_only_sddl;

#[test]
fn registry_key_sddl_grants_owner_key_access() {
    assert_eq!(
        owner_only_sddl("S-1-5-21-1000-2000-3000-1001", "KA", ""),
        "O:S-1-5-21-1000-2000-3000-1001D:P(A;;KA;;;S-1-5-21-1000-2000-3000-1001)"
    );
}

#[test]
fn file_sddl_grants_owner_full_access() {
    assert_eq!(
        owner_only_sddl("S-1-5-21-1000-2000-3000-1001", "FA", ""),
        "O:S-1-5-21-1000-2000-3000-1001D:P(A;;FA;;;S-1-5-21-1000-2000-3000-1001)"
    );
}

#[test]
fn folder_sddl_grants_owner_inheritable_full_access() {
    assert_eq!(
        owner_only_sddl("S-1-5-21-1000-2000-3000-1001", "FA", "OICI"),
        "O:S-1-5-21-1000-2000-3000-1001D:P(A;OICI;FA;;;S-1-5-21-1000-2000-3000-1001)"
    );
}

#[test]
fn sddl_uses_same_sid_for_owner_and_only_allow_entry() {
    for (sid, owner_prefix, entry_suffix) in [
        ("S-1-5-18", "O:S-1-5-18D:P(", ";;;S-1-5-18)"),
        (
            "S-1-5-21-1-2-3-500",
            "O:S-1-5-21-1-2-3-500D:P(",
            ";;;S-1-5-21-1-2-3-500)",
        ),
    ] {
        let sddl = owner_only_sddl(sid, "FA", "");
        assert!(sddl.starts_with(owner_prefix), "{sddl}");
        assert_eq!(sddl.matches("(A;").count(), 1, "{sddl}");
        assert!(sddl.ends_with(entry_suffix), "{sddl}");
    }
}
